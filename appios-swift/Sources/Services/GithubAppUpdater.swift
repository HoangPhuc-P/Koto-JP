import CryptoKit
import Foundation

struct VerifiedIosUpdate: Equatable {
    let versionName: String
    let buildNumber: Int
    let tagName: String
    let filename: String
    let sizeBytes: Int64
    let sha256Hex: String
    let downloadUrl: String
    let releasePageUrl: String
    let releaseNotes: String

    var altStoreUrl: URL? {
        guard let encoded = downloadUrl.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) else {
            return nil
        }
        return URL(string: "altstore://install?url=\(encoded)")
    }

    var sideStoreUrl: URL? {
        guard let encoded = downloadUrl.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) else {
            return nil
        }
        return URL(string: "sidestore://install?url=\(encoded)")
    }

    var releaseUrl: URL? {
        URL(string: releasePageUrl)
    }
}

enum IosUpdateCheckResult: Equatable {
    case upToDate(currentVersion: String)
    case available(VerifiedIosUpdate)
}

enum IosUpdateUiState: Equatable {
    case idle
    case checking
    case upToDate(currentVersion: String)
    case available(VerifiedIosUpdate)
    case error(String)
}

enum UpdateVerifier {
    static let allowedHosts: Set<String> = [
        "api.github.com",
        "github.com",
        "raw.githubusercontent.com",
        "objects.githubusercontent.com",
        "release-assets.githubusercontent.com",
        "github-releases.githubusercontent.com",
    ]

    static func isAllowedHttpsUrl(_ urlStr: String, repo: String) -> Bool {
        let trimmed = urlStr.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, !trimmed.contains("\\") else { return false }
        guard let components = URLComponents(string: trimmed),
              components.scheme?.lowercased() == "https",
              components.user == nil,
              components.password == nil,
              components.port == nil || components.port == 443,
              let rawHost = components.host,
              !rawHost.hasSuffix(".") else {
            return false
        }

        let host = rawHost.lowercased()
        guard allowedHosts.contains(host) else { return false }

        // Check path traversal strictly on percentEncodedPath (never query string, where
        // GitHub CDN signed redirects legitimately include %2F in rsct / sig params).
        let lowerPath = components.percentEncodedPath.lowercased()
        if lowerPath.contains("..") || lowerPath.contains("%2e") || lowerPath.contains("%2f") || lowerPath.contains("%5c") {
            return false
        }

        let normalizedRepo = repo.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        switch host {
        case "api.github.com":
            return lowerPath.hasPrefix("/repos/\(normalizedRepo)/")
        case "github.com":
            return lowerPath.hasPrefix("/\(normalizedRepo)/releases/download/")
        case "raw.githubusercontent.com":
            return lowerPath.hasPrefix("/\(normalizedRepo)/updater-metadata/")
        default:
            return true
        }
    }

    static func verifyEd25519Signature(
        message: Data,
        signatureB64: String,
        publicKeyB64: String
    ) -> Bool {
        guard let pubData = Data(base64Encoded: publicKeyB64.trimmingCharacters(in: .whitespacesAndNewlines)),
              pubData.count == 32,
              let sigData = Data(base64Encoded: signatureB64.trimmingCharacters(in: .whitespacesAndNewlines)),
              sigData.count == 64,
              let key = try? Curve25519.Signing.PublicKey(rawRepresentation: pubData) else {
            return false
        }
        return key.isValidSignature(sigData, for: message)
    }

    static func parseSemverTriple(_ raw: String) -> [Int]? {
        var clean = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        if clean.hasPrefix("v") || clean.hasPrefix("V") {
            clean.removeFirst()
        }
        let parts = clean.split(separator: ".", omittingEmptySubsequences: false)
        guard parts.count == 3 else { return nil }
        var nums: [Int] = []
        for part in parts {
            guard !part.isEmpty, part.allSatisfy({ $0.isASCII && $0.isNumber }),
                  let n = Int(part), n >= 0 else {
                return nil
            }
            nums.append(n)
        }
        return nums
    }

    static func compareSemver(_ a: String, _ b: String) -> Int {
        guard let pa = parseSemverTriple(a), let pb = parseSemverTriple(b) else { return 0 }
        for i in 0..<3 {
            if pa[i] != pb[i] {
                return pa[i] < pb[i] ? -1 : 1
            }
        }
        return 0
    }

    static func isValidUpgrade(
        remoteVersion: String,
        remoteBuild: Int,
        currentVersion: String,
        currentBuild: Int
    ) -> Bool {
        guard parseSemverTriple(remoteVersion) != nil, parseSemverTriple(currentVersion) != nil else {
            return false
        }
        let cmp = compareSemver(remoteVersion, currentVersion)
        if cmp > 0 { return true }
        if cmp == 0 && remoteBuild > currentBuild { return true }
        return false
    }
}

enum GithubAppUpdaterError: LocalizedError {
    case invalidUrl
    case network(String)
    case invalidPayload(String)
    case signatureInvalid

    var errorDescription: String? {
        switch self {
        case .invalidUrl:
            return "Từ chối chuyển hướng tới địa chỉ không an toàn."
        case .network(let msg), .invalidPayload(let msg):
            return msg
        case .signatureInvalid:
            return "Bản cập nhật không an toàn hoặc đã bị thay đổi. Đã hủy thông báo."
        }
    }
}

private final class AllowlistedRedirectDelegate: NSObject, URLSessionTaskDelegate {
    let repo: String
    init(repo: String) { self.repo = repo }

    func urlSession(
        _ session: URLSession,
        task: URLSessionTask,
        willPerformHTTPRedirection response: HTTPURLResponse,
        newRequest request: URLRequest,
        completionHandler: @escaping (URLRequest?) -> Void
    ) {
        guard let urlStr = request.url?.absoluteString,
              UpdateVerifier.isAllowedHttpsUrl(urlStr, repo: repo) else {
            completionHandler(nil)
            return
        }
        completionHandler(request)
    }
}

enum GithubAppUpdater {
    static let githubRepo = "HoangPhuc-P/Koto-JP"
    static let updatePublicKeyB64 = "XKsaqNPMy82qGRX4kjVVL05XiszeMNb6/HUXiq2Ynms="

    private static let maxApiBytes = 2 * 1024 * 1024
    private static let maxManifestBytes = 512 * 1024
    private static let maxSigBytes = 4 * 1024

    private static var cachedEtag: String?
    private static var cachedReleaseData: Data?

    static var currentVersion: String {
        (Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String) ?? "4.5.0"
    }

    static var currentBuild: Int {
        Int((Bundle.main.infoDictionary?["CFBundleVersion"] as? String) ?? "0") ?? 0
    }

    static func checkLatestUpdate(
        repo: String = githubRepo,
        publicKeyB64: String = updatePublicKeyB64,
        currentVersion: String = currentVersion,
        currentBuild: Int = currentBuild
    ) async throws -> IosUpdateCheckResult {
        let apiUrl = "https://api.github.com/repos/\(repo)/releases/latest"
        guard UpdateVerifier.isAllowedHttpsUrl(apiUrl, repo: repo), let url = URL(string: apiUrl) else {
            throw GithubAppUpdaterError.invalidUrl
        }

        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = 12
        config.timeoutIntervalForResource = 25
        let session = URLSession(configuration: config, delegate: AllowlistedRedirectDelegate(repo: repo), delegateQueue: nil)
        defer { session.finishTasksAndInvalidate() }

        var req = URLRequest(url: url)
        req.setValue("application/vnd.github+json", forHTTPHeaderField: "Accept")
        req.setValue("2022-11-28", forHTTPHeaderField: "X-GitHub-Api-Version")
        req.setValue("KotoJP-iOS/\(currentVersion)", forHTTPHeaderField: "User-Agent")
        if let etag = cachedEtag {
            req.setValue(etag, forHTTPHeaderField: "If-None-Match")
        }

        let (data, resp) = try await session.data(for: req)
        guard let http = resp as? HTTPURLResponse else {
            throw GithubAppUpdaterError.network("Không nhận được phản hồi hợp lệ từ GitHub.")
        }

        let releaseBody: Data
        if http.statusCode == 304, let prev = cachedReleaseData {
            releaseBody = prev
        } else if http.statusCode == 404 {
            throw GithubAppUpdaterError.network("Chưa có bản phát hành mới nào.")
        } else if http.statusCode == 403 || http.statusCode == 429 {
            throw GithubAppUpdaterError.network("Máy chủ đang bận, vui lòng thử lại sau ít phút.")
        } else if (200...299).contains(http.statusCode), data.count <= maxApiBytes {
            releaseBody = data
            cachedEtag = http.value(forHTTPHeaderField: "ETag")
            cachedReleaseData = data
        } else {
            throw GithubAppUpdaterError.network("Không thể kiểm tra cập nhật lúc này. Vui lòng thử lại sau.")
        }

        return try await parseAndVerifyRelease(
            releaseBody: releaseBody,
            repo: repo,
            publicKeyB64: publicKeyB64,
            currentVersion: currentVersion,
            currentBuild: currentBuild,
            fetcher: { targetUrl, maxBytes in
                try await fetchBounded(session: session, urlStr: targetUrl, repo: repo, maxBytes: maxBytes)
            }
        )
    }

    static func parseAndVerifyRelease(
        releaseBody: Data,
        repo: String,
        publicKeyB64: String,
        currentVersion: String,
        currentBuild: Int,
        fetcher: (String, Int) async throws -> Data
    ) async throws -> IosUpdateCheckResult {
        guard let rel = try JSONSerialization.jsonObject(with: releaseBody) as? [String: Any] else {
            throw GithubAppUpdaterError.invalidPayload("Thông tin bản phát hành không hợp lệ.")
        }
        let tagName = (rel["tag_name"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        let releaseNotesFallback = (rel["body"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        let assets = (rel["assets"] as? [[String: Any]]) ?? []

        var manifestAssetUrl = ""
        var sigAssetUrl = ""
        var assetSizes: [String: Int64] = [:]
        var assetUrls: [String: String] = [:]
        for obj in assets {
            let name = (obj["name"] as? String) ?? ""
            let dl = ((obj["browser_download_url"] as? String) ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
            if let sz = obj["size"] as? NSNumber { assetSizes[name] = sz.int64Value }
            if !dl.isEmpty { assetUrls[name] = dl }
            if name == "manifest.json" { manifestAssetUrl = dl }
            if name == "manifest.json.sig" { sigAssetUrl = dl }
        }

        var fetchedPair: (Data, Data)?
        // Prefer updater-metadata branch directly to avoid 302 redirects.
        if !tagName.isEmpty && !tagName.contains("..") {
            let rawBase = "https://raw.githubusercontent.com/\(repo)/updater-metadata"
            let candidates = [
                ("\(rawBase)/releases/\(tagName)/manifest.json", "\(rawBase)/releases/\(tagName)/manifest.json.sig"),
                ("\(rawBase)/latest/manifest.json", "\(rawBase)/latest/manifest.json.sig"),
            ]
            for (mUrl, sUrl) in candidates {
                if let mBytes = try? await fetcher(mUrl, maxManifestBytes),
                   let sBytes = try? await fetcher(sUrl, maxSigBytes),
                   let mObj = try? JSONSerialization.jsonObject(with: mBytes) as? [String: Any],
                   (mObj["tag"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines) == tagName {
                    fetchedPair = (mBytes, sBytes)
                    break
                }
            }
        }
        if fetchedPair == nil, !manifestAssetUrl.isEmpty, !sigAssetUrl.isEmpty {
            let mBytes = try await fetcher(manifestAssetUrl, maxManifestBytes)
            let sBytes = try await fetcher(sigAssetUrl, maxSigBytes)
            fetchedPair = (mBytes, sBytes)
        }

        guard let (manifestBytes, sigBytes) = fetchedPair else {
            throw GithubAppUpdaterError.invalidPayload("Bản phát hành \(tagName) thiếu thông tin xác thực.")
        }
        let sigText = String(data: sigBytes, encoding: .utf8) ?? ""
        guard UpdateVerifier.verifyEd25519Signature(message: manifestBytes, signatureB64: sigText, publicKeyB64: publicKeyB64) else {
            throw GithubAppUpdaterError.signatureInvalid
        }

        return try verifyManifestData(
            manifestBytes,
            expectedRepo: repo,
            expectedTag: tagName,
            assetSizes: assetSizes,
            assetUrls: assetUrls,
            releaseNotesFallback: releaseNotesFallback,
            currentVersion: currentVersion,
            currentBuild: currentBuild
        )
    }

    static func verifyManifestData(
        _ data: Data,
        expectedRepo: String,
        expectedTag: String,
        assetSizes: [String: Int64],
        assetUrls: [String: String],
        releaseNotesFallback: String,
        currentVersion: String,
        currentBuild: Int
    ) throws -> IosUpdateCheckResult {
        guard let m = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw GithubAppUpdaterError.invalidPayload("Định dạng manifest không hợp lệ.")
        }
        guard (m["schema_version"] as? Int) == 1 else {
            throw GithubAppUpdaterError.invalidPayload("Định dạng bản cập nhật không được hỗ trợ.")
        }
        guard ((m["app"] as? String) ?? "").lowercased() == "kotojp",
              ((m["repo"] as? String) ?? "").lowercased() == expectedRepo.lowercased(),
              ((m["tag"] as? String) ?? "").trimmingCharacters(in: .whitespacesAndNewlines) == expectedTag else {
            throw GithubAppUpdaterError.invalidPayload("Thông tin bản cập nhật không đồng nhất.")
        }

        let manifestVersion = ((m["version"] as? String) ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        let notes = ((m["release_notes"] as? String) ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        let finalNotes = notes.isEmpty ? releaseNotesFallback : notes

        guard let iosObj = m["ios_ipa"] as? [String: Any] else {
            // If release manifest doesn't yet include ios_ipa, still check semver and link to GitHub Release.
            if UpdateVerifier.isValidUpgrade(
                remoteVersion: manifestVersion,
                remoteBuild: currentBuild,
                currentVersion: currentVersion,
                currentBuild: currentBuild
            ) {
                return .available(
                    VerifiedIosUpdate(
                        versionName: manifestVersion,
                        buildNumber: currentBuild,
                        tagName: expectedTag,
                        filename: "KotoJP-ios-unsigned.ipa",
                        sizeBytes: assetSizes["KotoJP-ios-unsigned.ipa"] ?? 0,
                        sha256Hex: "",
                        downloadUrl: assetUrls["KotoJP-ios-unsigned.ipa"] ?? "https://github.com/\(expectedRepo)/releases/download/\(expectedTag)/KotoJP-ios-unsigned.ipa",
                        releasePageUrl: "https://github.com/\(expectedRepo)/releases/tag/\(expectedTag)",
                        releaseNotes: finalNotes
                    )
                )
            }
            return .upToDate(currentVersion: currentVersion)
        }

        let filename = (iosObj["filename"] as? String) ?? "KotoJP-ios-unsigned.ipa"
        let buildNum = (iosObj["build_number"] as? Int) ?? currentBuild
        let sizeBytes = (iosObj["size"] as? NSNumber)?.int64Value ?? 0
        let sha256 = ((iosObj["sha256"] as? String) ?? "").trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let dlUrl = ((iosObj["download_url"] as? String) ?? "").trimmingCharacters(in: .whitespacesAndNewlines)

        guard sizeBytes > 0, sha256.count == 64, UpdateVerifier.isAllowedHttpsUrl(dlUrl, repo: expectedRepo) else {
            throw GithubAppUpdaterError.invalidPayload("Thông tin tệp cập nhật iOS không hợp lệ.")
        }
        if let actualSize = assetSizes[filename], actualSize != sizeBytes {
            throw GithubAppUpdaterError.invalidPayload("Kích thước tệp cập nhật iOS không khớp bản phát hành.")
        }
        guard UpdateVerifier.isValidUpgrade(
            remoteVersion: manifestVersion,
            remoteBuild: buildNum,
            currentVersion: currentVersion,
            currentBuild: currentBuild
        ) else {
            return .upToDate(currentVersion: currentVersion)
        }

        return .available(
            VerifiedIosUpdate(
                versionName: manifestVersion,
                buildNumber: buildNum,
                tagName: expectedTag,
                filename: filename,
                sizeBytes: sizeBytes,
                sha256Hex: sha256,
                downloadUrl: dlUrl,
                releasePageUrl: "https://github.com/\(expectedRepo)/releases/tag/\(expectedTag)",
                releaseNotes: finalNotes
            )
        )
    }

    private static func fetchBounded(
        session: URLSession,
        urlStr: String,
        repo: String,
        maxBytes: Int
    ) async throws -> Data {
        guard UpdateVerifier.isAllowedHttpsUrl(urlStr, repo: repo), let url = URL(string: urlStr) else {
            throw GithubAppUpdaterError.invalidUrl
        }
        let (data, resp) = try await session.data(from: url)
        guard let http = resp as? HTTPURLResponse, (200...299).contains(http.statusCode), data.count <= maxBytes else {
            throw GithubAppUpdaterError.network("Không thể tải tệp xác thực bản cập nhật.")
        }
        return data
    }
}
