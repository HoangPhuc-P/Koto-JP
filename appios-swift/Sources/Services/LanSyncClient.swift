import CryptoKit
import Foundation
import Security

struct SyncQrParams: Equatable, Hashable {
    let ips: [String]
    let port: Int
    let keyB64: String
    let pin: String
    let certFpB64: String
    let host: String
}

enum LanSyncError: LocalizedError, Equatable {
    case invalidQrUri
    case invalidCertFingerprint
    case httpClientError(statusCode: Int)
    case httpServerError(statusCode: Int)
    case responseTooLarge
    case connectionFailed(detail: String)

    var errorDescription: String? {
        switch self {
        case .invalidQrUri:
            return "Mã ghép nối không hợp lệ hoặc đã hết hạn. Hãy quét lại mã QR mới nhất trên máy tính."
        case .invalidCertFingerprint:
            return "Mã QR thiếu mã xác thực bảo mật. Hãy cập nhật KotoJP trên máy tính lên phiên bản mới."
        case .httpClientError(let code):
            if code == 401 || code == 403 {
                return "Mã PIN ghép nối không đúng hoặc phiên đồng bộ đã hết hạn (mã \(code))."
            }
            if code == 429 {
                return "Máy tính đang tạm khóa đồng bộ do nhập sai nhiều lần. Hãy tạo mã QR mới trên máy tính."
            }
            return "Máy tính từ chối yêu cầu đồng bộ (mã \(code))."
        case .httpServerError(let code):
            return "Máy tính gặp sự cố khi xử lý đồng bộ (mã \(code))."
        case .responseTooLarge:
            return "Gói dữ liệu đồng bộ vượt quá giới hạn an toàn (16 MB)."
        case .connectionFailed(let detail):
            return "Không thể kết nối máy tính. Hãy đảm bảo iPhone và máy tính đang dùng chung mạng Wi-Fi. (\(detail))"
        }
    }
}

/// Pinned-TLS + AES-256-GCM 2-way LAN sync client matching PC (`sync_server.rs`) and Android (`LanSyncClient.kt`).
enum LanSyncClient {
    static let maxResponseBytes = 16 * 1024 * 1024
    static let connectTimeoutSec: TimeInterval = 4.0
    static let resourceTimeoutSec: TimeInterval = 15.0

    // MARK: - Strict Input Validation

    static func isPrivateIPv4(_ ip: String) -> Bool {
        let trimmed = ip.trimmingCharacters(in: .whitespacesAndNewlines)
        let parts = trimmed.split(separator: ".", omittingEmptySubsequences: false)
        guard parts.count == 4 else { return false }
        var octets: [Int] = []
        octets.reserveCapacity(4)
        for part in parts {
            guard !part.isEmpty, part.count <= 3, part.allSatisfy({ $0.isASCII && $0.isNumber }),
                  !(part.count > 1 && part.first == "0"),
                  let value = Int(part), (0...255).contains(value) else {
                return false
            }
            octets.append(value)
        }
        let a = octets[0]
        let b = octets[1]
        return a == 10 || (a == 172 && (16...31).contains(b)) || (a == 192 && b == 168)
    }

    static func isValidPin(_ pin: String) -> Bool {
        pin.count == 6 && pin.allSatisfy { $0.isASCII && $0.isNumber }
    }

    static func decodeBase64Url(_ input: String) -> Data? {
        let clean = input.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !clean.isEmpty else { return nil }
        var standard = clean
            .replacingOccurrences(of: "-", with: "+")
            .replacingOccurrences(of: "_", with: "/")
        let remainder = standard.count % 4
        if remainder == 1 { return nil }
        if remainder > 0 {
            standard.append(String(repeating: "=", count: 4 - remainder))
        }
        return Data(base64Encoded: standard)
    }

    static func decodeCertFingerprint(_ fpB64: String) -> Data? {
        guard let data = decodeBase64Url(fpB64), data.count == 32 else { return nil }
        return data
    }

    static func isValidSyncKey(_ keyB64: String) -> Bool {
        let clean = keyB64.trimmingCharacters(in: .whitespacesAndNewlines)
        guard clean.count >= 32 else { return false }
        if let urlData = decodeBase64Url(clean), urlData.count == 32 {
            return true
        }
        if let stdData = Data(base64Encoded: clean), stdData.count == 32 {
            return true
        }
        return false
    }

    static func parseQrUri(_ raw: String) -> SyncQrParams? {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let components = URLComponents(string: trimmed),
              components.scheme?.lowercased() == "kotojp",
              components.host?.lowercased() == "sync",
              let items = components.queryItems else {
            return nil
        }

        func param(_ name: String) -> String? {
            items.first(where: { $0.name == name })?.value?.trimmingCharacters(in: .whitespacesAndNewlines)
        }

        if let version = param("v"), !version.isEmpty, version != "2" {
            return nil
        }

        let ipsRaw = param("ips") ?? ""
        let ips = ipsRaw
            .split(separator: ",")
            .map { String($0).trimmingCharacters(in: .whitespacesAndNewlines) }
            .filter { isPrivateIPv4($0) }

        guard !ips.isEmpty,
              let portStr = param("port"),
              let port = Int(portStr),
              (1...65535).contains(port),
              let key = param("key"), isValidSyncKey(key),
              let pin = param("pin"), isValidPin(pin),
              let fp = param("fp"), decodeCertFingerprint(fp) != nil else {
            return nil
        }

        let host = param("host") ?? ""
        return SyncQrParams(
            ips: ips,
            port: port,
            keyB64: key,
            pin: pin,
            certFpB64: fp,
            host: host
        )
    }

    // MARK: - Pinned TLS Sync Transport

    static func syncWithHost(
        params: SyncQrParams,
        localBackupJson: String,
        allowLoopback: Bool = false
    ) async throws -> String {
        guard let expectedFingerprint = decodeCertFingerprint(params.certFpB64) else {
            throw LanSyncError.invalidCertFingerprint
        }

        let encryptedBody = try encryptSyncPayload(json: localBackupJson, keyB64: params.keyB64)
        var lastError: Error?

        for ip in params.ips {
            let allowed = isPrivateIPv4(ip) || (allowLoopback && ip == "127.0.0.1")
            guard allowed else { continue }

            guard let url = URL(string: "https://\(ip):\(params.port)/kotojp/sync") else {
                continue
            }

            let delegate = PinnedTlsDelegate(
                expectedSha256Der: expectedFingerprint,
                allowLoopback: allowLoopback
            )
            let config = URLSessionConfiguration.ephemeral
            config.timeoutIntervalForRequest = connectTimeoutSec
            config.timeoutIntervalForResource = resourceTimeoutSec
            config.requestCachePolicy = .reloadIgnoringLocalCacheData
            config.urlCache = nil

            let session = URLSession(configuration: config, delegate: delegate, delegateQueue: nil)
            defer { session.finishTasksAndInvalidate() }

            var request = URLRequest(url: url)
            request.httpMethod = "POST"
            request.setValue("application/octet-stream", forHTTPHeaderField: "Content-Type")
            request.setValue(params.pin, forHTTPHeaderField: "X-KotoJP-Pin")
            request.httpBody = encryptedBody

            do {
                let (asyncBytes, response) = try await session.bytes(for: request)
                guard let http = response as? HTTPURLResponse else {
                    throw LanSyncError.connectionFailed(detail: "Phản hồi không hợp lệ")
                }

                if http.statusCode != 200 {
                    // Fail-fast on 4xx so we never retry across IPs and burn PC's 5-strike rate limiter.
                    if (400...499).contains(http.statusCode) {
                        throw LanSyncError.httpClientError(statusCode: http.statusCode)
                    }
                    throw LanSyncError.httpServerError(statusCode: http.statusCode)
                }

                if http.expectedContentLength > Int64(maxResponseBytes) {
                    asyncBytes.task.cancel()
                    throw LanSyncError.responseTooLarge
                }

                var data = Data()
                if http.expectedContentLength > 0 {
                    data.reserveCapacity(min(Int(http.expectedContentLength), maxResponseBytes))
                }
                for try await byte in asyncBytes {
                    if data.count >= maxResponseBytes {
                        asyncBytes.task.cancel()
                        throw LanSyncError.responseTooLarge
                    }
                    data.append(byte)
                }

                return try decryptSyncPayload(blob: data, keyB64: params.keyB64)
            } catch let error as LanSyncError {
                if case .httpClientError = error {
                    throw error
                }
                if case .responseTooLarge = error {
                    throw error
                }
                lastError = error
            } catch is CancellationError {
                throw CancellationError()
            } catch {
                lastError = error
            }
        }

        let detail = lastError?.localizedDescription ?? "hết thời gian chờ"
        throw LanSyncError.connectionFailed(detail: detail)
    }

    /// Constant-time 32-byte digest comparison to prevent timing leaks.
    static func constantTimeEqual(_ lhs: Data, _ rhs: Data) -> Bool {
        guard lhs.count == rhs.count else { return false }
        var diff: UInt8 = 0
        for (a, b) in zip(lhs, rhs) {
            diff |= (a ^ b)
        }
        return diff == 0
    }
}

private final class PinnedTlsDelegate: NSObject, URLSessionDelegate, URLSessionTaskDelegate {
    private let expectedSha256Der: Data
    private let allowLoopback: Bool

    init(expectedSha256Der: Data, allowLoopback: Bool) {
        self.expectedSha256Der = expectedSha256Der
        self.allowLoopback = allowLoopback
    }

    func urlSession(
        _ session: URLSession,
        task: URLSessionTask,
        willPerformHTTPRedirection response: HTTPURLResponse,
        newRequest request: URLRequest,
        completionHandler: @escaping (URLRequest?) -> Void
    ) {
        // Refuse all redirects to prevent SSRF or redirect downgrade attacks.
        completionHandler(nil)
    }

    func urlSession(
        _ session: URLSession,
        didReceive challenge: URLAuthenticationChallenge,
        completionHandler: @escaping (URLSession.AuthChallengeDisposition, URLCredential?) -> Void
    ) {
        guard challenge.protectionSpace.authenticationMethod == NSURLAuthenticationMethodServerTrust,
              let serverTrust = challenge.protectionSpace.serverTrust else {
            completionHandler(.cancelAuthenticationChallenge, nil)
            return
        }

        let host = challenge.protectionSpace.host
        let hostAllowed = LanSyncClient.isPrivateIPv4(host) || (allowLoopback && host == "127.0.0.1")
        guard hostAllowed else {
            completionHandler(.cancelAuthenticationChallenge, nil)
            return
        }

        guard let certChain = SecTrustCopyCertificateChain(serverTrust) as? [SecCertificate],
              let leafCert = certChain.first else {
            completionHandler(.cancelAuthenticationChallenge, nil)
            return
        }

        let leafDer = SecCertificateCopyData(leafCert) as Data
        let digest = Data(SHA256.hash(data: leafDer))

        if LanSyncClient.constantTimeEqual(digest, expectedSha256Der) {
            completionHandler(.useCredential, URLCredential(trust: serverTrust))
        } else {
            completionHandler(.cancelAuthenticationChallenge, nil)
        }
    }
}
