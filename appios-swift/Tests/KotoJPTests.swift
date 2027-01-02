import XCTest
import CryptoKit
import Foundation
@testable import KotoJP

final class KotoJPTests: XCTestCase {

    // MARK: - LanSyncClient: RFC1918 Private IPv4 Validation

    func testPrivateIPv4AcceptsRfc1918Ranges() {
        XCTAssertTrue(LanSyncClient.isPrivateIPv4("10.0.0.1"))
        XCTAssertTrue(LanSyncClient.isPrivateIPv4("10.255.255.254"))
        XCTAssertTrue(LanSyncClient.isPrivateIPv4("172.16.0.1"))
        XCTAssertTrue(LanSyncClient.isPrivateIPv4("172.31.255.254"))
        XCTAssertTrue(LanSyncClient.isPrivateIPv4("192.168.0.1"))
        XCTAssertTrue(LanSyncClient.isPrivateIPv4("192.168.1.105"))
    }

    func testPrivateIPv4RejectsPublicLoopbackAndMalformed() {
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("8.8.8.8"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("1.1.1.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("127.0.0.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("172.15.0.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("172.32.0.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("192.167.1.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("192.168.1.256"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("192.168.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("evil.com"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4(""))
    }

    func testPrivateIPv4RejectsLeadingZeros() {
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("010.0.0.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("10.00.0.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("172.016.0.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("192.168.01.1"))
        XCTAssertFalse(LanSyncClient.isPrivateIPv4("192.168.1.001"))
        XCTAssertTrue(LanSyncClient.isPrivateIPv4("10.0.0.1"))
        XCTAssertTrue(LanSyncClient.isPrivateIPv4("192.168.0.1"))
    }

    // MARK: - LanSyncClient: PIN, Sync Key, Cert Fingerprint

    func testPinValidation() {
        XCTAssertTrue(LanSyncClient.isValidPin("000000"))
        XCTAssertTrue(LanSyncClient.isValidPin("482910"))
        XCTAssertFalse(LanSyncClient.isValidPin("12345"))
        XCTAssertFalse(LanSyncClient.isValidPin("1234567"))
        XCTAssertFalse(LanSyncClient.isValidPin("12345a"))
        XCTAssertFalse(LanSyncClient.isValidPin(""))
    }

    func testSyncKeyAndFingerprintValidation() {
        let bytes32 = Data((0..<32).map { UInt8($0) })
        let stdB64 = bytes32.base64EncodedString()
        let urlB64 = stdB64
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")

        XCTAssertTrue(LanSyncClient.isValidSyncKey(stdB64))
        XCTAssertTrue(LanSyncClient.isValidSyncKey(urlB64))
        XCTAssertEqual(LanSyncClient.decodeCertFingerprint(urlB64), bytes32)

        let shortB64 = Data([1, 2, 3, 4]).base64EncodedString()
        XCTAssertFalse(LanSyncClient.isValidSyncKey(shortB64))
        XCTAssertNil(LanSyncClient.decodeCertFingerprint(shortB64))
        XCTAssertNil(LanSyncClient.decodeCertFingerprint("not-base64!!!"))
    }

    func testParseQrUriValidAndFiltersPublicIps() {
        let keyBytes = Data(repeating: 0xAB, count: 32)
        let fpBytes = Data(repeating: 0xCD, count: 32)
        let keyUrl = keyBytes.base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
        let fpUrl = fpBytes.base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")

        let uri = "kotojp://sync?v=2&ips=8.8.8.8,192.168.1.42,10.0.0.9&port=48123&key=\(keyUrl)&pin=654321&fp=\(fpUrl)&host=MY-PC"
        let parsed = LanSyncClient.parseQrUri(uri)

        XCTAssertNotNil(parsed)
        XCTAssertEqual(parsed?.ips, ["192.168.1.42", "10.0.0.9"])
        XCTAssertEqual(parsed?.port, 48123)
        XCTAssertEqual(parsed?.pin, "654321")
        XCTAssertEqual(parsed?.host, "MY-PC")
    }

    func testParseQrUriRejectsInvalidSchemeVersionPortOrMissingFp() {
        let keyUrl = Data(repeating: 0x11, count: 32).base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
        let fpUrl = Data(repeating: 0x22, count: 32).base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")

        // Wrong scheme
        XCTAssertNil(LanSyncClient.parseQrUri("https://sync?v=2&ips=192.168.1.2&port=8080&key=\(keyUrl)&pin=123456&fp=\(fpUrl)"))
        // Unsupported version
        XCTAssertNil(LanSyncClient.parseQrUri("kotojp://sync?v=99&ips=192.168.1.2&port=8080&key=\(keyUrl)&pin=123456&fp=\(fpUrl)"))
        // Only public IPs
        XCTAssertNil(LanSyncClient.parseQrUri("kotojp://sync?v=2&ips=1.2.3.4&port=8080&key=\(keyUrl)&pin=123456&fp=\(fpUrl)"))
        // Missing fp
        XCTAssertNil(LanSyncClient.parseQrUri("kotojp://sync?v=2&ips=192.168.1.2&port=8080&key=\(keyUrl)&pin=123456"))
        // Out of range port
        XCTAssertNil(LanSyncClient.parseQrUri("kotojp://sync?v=2&ips=192.168.1.2&port=70000&key=\(keyUrl)&pin=123456&fp=\(fpUrl)"))
    }

    func testConstantTimeEqual() {
        let a = Data([1, 2, 3, 4])
        let b = Data([1, 2, 3, 4])
        let c = Data([1, 2, 3, 5])
        XCTAssertTrue(LanSyncClient.constantTimeEqual(a, b))
        XCTAssertFalse(LanSyncClient.constantTimeEqual(a, c))
        XCTAssertFalse(LanSyncClient.constantTimeEqual(a, Data([1, 2])))
    }

    // MARK: - KanjiSvgParser Tests

    func testKanjiSvgParserParsesCompactKanjiVgPaths() {
        // Real KanjiVG-style strokes with compact signed numbers & relative cubic/smooth commands
        let samplePaths = """
        M18.75,36.64c1.38,0.45,3.91,0.57,5.28,0.45c11.72-1.02,43.09-4.72,58.09-5.04c2.3-0.05,3.68,0.22,4.83,0.44
        M52.5,14.25c0.94,0.94,1.25,2.25,1.25,3.75s-0.25,65.5-0.25,75.25
        M30,50L70,50H80V75Q60,85,40,75T20,75Z
        """
        let strokes = KanjiSvgParser.parseAll(samplePaths)
        XCTAssertEqual(strokes.count, 3)

        XCTAssertEqual(strokes[0].startPoint.x, 18.75, accuracy: 0.01)
        XCTAssertEqual(strokes[0].startPoint.y, 36.64, accuracy: 0.01)
        XCTAssertFalse(strokes[0].path.isEmpty)

        XCTAssertEqual(strokes[1].startPoint.x, 52.5, accuracy: 0.01)
        XCTAssertEqual(strokes[1].startPoint.y, 14.25, accuracy: 0.01)
        XCTAssertFalse(strokes[1].path.isEmpty)

        XCTAssertEqual(strokes[2].startPoint.x, 30.0, accuracy: 0.01)
        XCTAssertEqual(strokes[2].startPoint.y, 50.0, accuracy: 0.01)
        XCTAssertFalse(strokes[2].path.isEmpty)
    }

    func testKanjiSvgParserHandlesEmptyAndInvalidInput() {
        XCTAssertTrue(KanjiSvgParser.parseAll("").isEmpty)
        XCTAssertNil(KanjiSvgParser.parseStroke("   "))
        XCTAssertNil(KanjiSvgParser.parseStroke("L10,20"))
    }

    // MARK: - PitchAccentView Mora & Contour Tests

    func testPitchAccentMoraSplittingAndLevels() {
        XCTAssertEqual(PitchAccentView.splitMorae("きょうと"), ["きょ", "う", "と"])
        XCTAssertEqual(PitchAccentView.splitMorae("しゃしん"), ["しゃ", "し", "ん"])

        // Heiban [0]: L H H (particle H)
        XCTAssertEqual(PitchAccentView.pitchLevels(moraCount: 3, accent: 0), [false, true, true, true])
        // Atamadaka [1]: H L L (particle L)
        XCTAssertEqual(PitchAccentView.pitchLevels(moraCount: 3, accent: 1), [true, false, false, false])
        // Nakadaka [2]: L H L (particle L)
        XCTAssertEqual(PitchAccentView.pitchLevels(moraCount: 3, accent: 2), [false, true, false, false])
    }

    // MARK: - v4.2.0 Model & Cloud Sync Logic Tests

    func testPracticeSubModeAndCourseSegmentIncludeNewModes() {
        XCTAssertEqual(PracticeSubMode.allCases.count, 4)
        XCTAssertTrue(PracticeSubMode.allCases.contains(.mockExam))
        XCTAssertEqual(PracticeSubMode.mockExam.title, "Thi thử JLPT")

        XCTAssertEqual(CourseSegment.allCases.count, 5)
        XCTAssertTrue(CourseSegment.allCases.contains(.kanji))
        XCTAssertEqual(CourseSegment.kanji.title, "Kanji")
        XCTAssertTrue(CourseSegment.allCases.contains(.reading))
        XCTAssertEqual(CourseSegment.reading.title, "Đọc hiểu")

        XCTAssertEqual(GrammarQuizModeOption.meaning.rawValue, "meaning")
        XCTAssertEqual(GrammarQuizModeOption.fillBlank.rawValue, "fill_blank")
    }

    func testCloudSyncTargetFilenameSelection() {
        XCTAssertEqual(
            CloudFolderSyncManager.targetFilename(forPassphrase: nil),
            CloudFolderSyncManager.plainBackupFilename
        )
        XCTAssertEqual(
            CloudFolderSyncManager.targetFilename(forPassphrase: "   "),
            CloudFolderSyncManager.plainBackupFilename
        )
        XCTAssertEqual(
            CloudFolderSyncManager.targetFilename(forPassphrase: "secret-pass"),
            CloudFolderSyncManager.encryptedBackupFilename
        )
    }

    func testCloudSyncAtomicWriteAndReadRoundTrip() throws {
        let tempDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("kotojp-cloud-test-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }

        XCTAssertNil(try CloudFolderSyncManager.readExistingBackup(in: tempDir))

        let plainURL = tempDir.appendingPathComponent(CloudFolderSyncManager.plainBackupFilename)
        try CloudFolderSyncManager.writeAtomically(content: "{\"version\":1}", to: plainURL)
        XCTAssertEqual(try CloudFolderSyncManager.readExistingBackup(in: tempDir), "{\"version\":1}")

        // Overwrite atomically
        try CloudFolderSyncManager.writeAtomically(content: "{\"version\":2}", to: plainURL)
        XCTAssertEqual(try CloudFolderSyncManager.readExistingBackup(in: tempDir), "{\"version\":2}")

        // Encrypted file takes precedence over plaintext when both exist
        let encURL = tempDir.appendingPathComponent(CloudFolderSyncManager.encryptedBackupFilename)
        try CloudFolderSyncManager.writeAtomically(content: "KOTOENC1:payload", to: encURL)
        XCTAssertEqual(try CloudFolderSyncManager.readExistingBackup(in: tempDir), "KOTOENC1:payload")
    }

    func testAppSettingsStateDefaultsForV42() {
        let settings = AppSettingsState()
        XCTAssertFalse(settings.cloudSyncEncrypted)
        XCTAssertFalse(settings.advancedSrsExpanded)
        XCTAssertEqual(settings.dailyGoal, 20)
        XCTAssertEqual(settings.fsrsRetention, 0.90, accuracy: 0.001)
    }

    func testCloudSyncDetectsEncryptedMagicPrefixes() {
        XCTAssertTrue(CloudFolderSyncManager.isEncryptedBackupPayload("KOTOENC1:abcdef"))
        XCTAssertTrue(CloudFolderSyncManager.isEncryptedBackupPayload("KOTOENC2:abcdef"))
        XCTAssertTrue(CloudFolderSyncManager.isEncryptedBackupPayload("  KOTOENC2:abcdef\n"))
        XCTAssertFalse(CloudFolderSyncManager.isEncryptedBackupPayload("{\"version\":2}"))
        XCTAssertFalse(CloudFolderSyncManager.isEncryptedBackupPayload(""))
    }

    @MainActor
    func testDeepLinkSetsPendingConfirmationWithoutAutoSync() {
        let keyUrl = Data(repeating: 0xAA, count: 32).base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
        let fpUrl = Data(repeating: 0xBB, count: 32).base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")

        let uri = "kotojp://sync?v=2&ips=192.168.1.42&port=48123&key=\(keyUrl)&pin=654321&fp=\(fpUrl)&host=MY-PC"
        let vm = KotoViewModel()
        vm.handleLanSyncDeepLink(uri)

        XCTAssertEqual(vm.selectedTab, .stats)
        XCTAssertTrue(vm.showLanSyncSheet)
        XCTAssertFalse(vm.isSyncingLan)
        XCTAssertEqual(vm.pendingLanSyncParams?.ips, ["192.168.1.42"])
        XCTAssertEqual(vm.pendingLanSyncParams?.port, 48123)
        XCTAssertEqual(vm.pendingLanSyncParams?.host, "MY-PC")
        XCTAssertNil(vm.lanSyncStatus)

        vm.cancelPendingLanSync()
        XCTAssertNil(vm.pendingLanSyncParams)
        XCTAssertFalse(vm.isSyncingLan)

        vm.handleLanSyncDeepLink("kotojp://sync?v=2&ips=8.8.8.8&port=8080")
        XCTAssertNil(vm.pendingLanSyncParams)
        XCTAssertNotNil(vm.lanSyncStatus)
        XCTAssertFalse(vm.isSyncingLan)
    }

    // MARK: - Phase 3 N5–N1 Parity Model Tests

    func testDailyPlanStatusIncludesKanjiFields() {
        let status = DailyPlanStatus(
            reviewedToday: 12,
            dailyGoal: 20,
            grammarDue: 4,
            grammarReviewedToday: 2,
            kanjiDue: 6,
            kanjiReviewedToday: 3,
            readingDoneToday: 1,
            streakDays: 5,
            streakFreezes: 1,
            freezeUsedRecently: false
        )
        XCTAssertEqual(status.kanjiDue, 6)
        XCTAssertEqual(status.kanjiReviewedToday, 3)
        XCTAssertEqual(status.reviewedToday, 12)
        XCTAssertEqual(status.dailyGoal, 20)
    }

    func testLevelProgressAndExamHistoryModels() {
        let summary = LevelProgressSummary(
            level: "N5",
            vocabTotal: 666,
            vocabMastered: 120,
            vocabDue: 15,
            kanjiTotal: 103,
            kanjiMastered: 25,
            kanjiDue: 8,
            grammarTotal: 80,
            grammarMastered: 12,
            grammarDue: 5,
            readingTotal: 10,
            readingCompleted: 3,
            bestMockScore: 78,
            mockExamPassedCount: 1
        )
        XCTAssertEqual(summary.id, "N5")
        XCTAssertEqual(summary.vocabTotal, 666)
        XCTAssertEqual(summary.kanjiMastered, 25)
        XCTAssertEqual(summary.bestMockScore, 78)

        let section = ExamSectionScore(
            section: "choukai",
            labelVi: "Nghe hiểu · TTS (聴解)",
            correct: 4,
            total: 5,
            scorePct: 80,
            passedSection: true
        )
        let record = ExamHistoryRecord(
            id: "exam-1",
            jlptLevel: "N5",
            preset: "quick",
            totalScore: 80,
            passed: true,
            sectionScores: [section],
            takenAt: 1_700_000_000
        )
        XCTAssertEqual(record.id, "exam-1")
        XCTAssertEqual(record.jlptLevel, "N5")
        XCTAssertTrue(record.passed)
        XCTAssertEqual(record.sectionScores.first?.id, "choukai")
    }

    func testKanjiCardEntryAndTargetLevelMapping() {
        let info = KanjiInfo(
            character: "日",
            hanviet: "NHẬT",
            onReadings: "ニチ, ジツ",
            kunReadings: "ひ, か",
            meaningVi: "Mặt trời, ngày",
            meaningEn: "sun, day",
            radical: "日",
            strokeCount: 4,
            jlpt: "N5",
            grade: 1,
            strokePaths: "M10,10L90,10"
        )
        let entry = KanjiCardEntry(
            info: info,
            srsState: .review,
            dueAt: 1_700_000_000,
            reps: 3,
            lapses: 0,
            stability: 4.5,
            difficulty: 5.0,
            isMastered: true,
            bestStrokeScore: 92
        )
        XCTAssertEqual(entry.id, "日")
        XCTAssertTrue(entry.isMastered)
        XCTAssertEqual(entry.bestStrokeScore, 92)

        XCTAssertEqual(TargetJlptOption.beginner.coreLevelFilter, "N5")
        XCTAssertEqual(TargetJlptOption.n3.coreLevelFilter, "N3")
        XCTAssertEqual(TargetJlptOption.all.coreLevelFilter, "")
    }

    func testWcagLightAndDarkPaletteContrast() {
        func luminance(_ hex: UInt32) -> Double {
            func lin(_ c: Double) -> Double { c <= 0.03928 ? c / 12.92 : pow((c + 0.055) / 1.055, 2.4) }
            let r = lin(Double((hex >> 16) & 0xFF) / 255.0)
            let g = lin(Double((hex >> 8) & 0xFF) / 255.0)
            let b = lin(Double(hex & 0xFF) / 255.0)
            return 0.2126 * r + 0.7152 * g + 0.0722 * b
        }
        func ratio(_ a: UInt32, _ b: UInt32) -> Double {
            let l1 = luminance(a), l2 = luminance(b)
            return (max(l1, l2) + 0.05) / (min(l1, l2) + 0.05)
        }
        XCTAssertGreaterThanOrEqual(ratio(0x090E1A, 0xFFFFFF), 7.0)
        XCTAssertGreaterThanOrEqual(ratio(0xFFFFFF, 0x111827), 7.0)
        XCTAssertGreaterThanOrEqual(ratio(0xCBD5E1, 0x111827), 7.0)
        XCTAssertGreaterThanOrEqual(ratio(0xFFFFFF, 0x4338CA), 5.5)
        XCTAssertGreaterThanOrEqual(ratio(0xFFFFFF, 0x4F46E5), 5.5)
        XCTAssertGreaterThanOrEqual(ratio(0x818CF8, 0x111827), 5.5)
        XCTAssertGreaterThanOrEqual(ratio(0xFB7185, 0x111827), 5.5)
    }

    // MARK: - v4.6.0 Signed iOS Updater Tests

    func testUpdateVerifierAllowsRealGithubRedirectWithEncodedQuery() {
        let repo = "HoangPhuc-P/Koto-JP"
        XCTAssertTrue(UpdateVerifier.isAllowedHttpsUrl("https://api.github.com/repos/\(repo)/releases/latest", repo: repo))
        XCTAssertTrue(UpdateVerifier.isAllowedHttpsUrl("https://raw.githubusercontent.com/\(repo)/updater-metadata/latest/manifest.json", repo: repo))
        XCTAssertTrue(UpdateVerifier.isAllowedHttpsUrl(
            "https://release-assets.githubusercontent.com/github-production-release-asset/1495820924/abc?rsct=application%2Foctet-stream&sig=K65xf4v%2FPAEYu41zQ%3D",
            repo: repo
        ))
        XCTAssertTrue(UpdateVerifier.isAllowedHttpsUrl(
            "https://github-releases.githubusercontent.com/1495820924/abc?response-content-type=application%2Foctet-stream",
            repo: repo
        ))
        // Path traversal remains strictly rejected
        XCTAssertFalse(UpdateVerifier.isAllowedHttpsUrl("https://github.com/\(repo)/releases/download/v4.6.0/sub%2fevil.ipa", repo: repo))
        XCTAssertFalse(UpdateVerifier.isAllowedHttpsUrl("https://github.com/\(repo)/releases/download/v4.6.0/%2e%2e/evil.ipa", repo: repo))
        XCTAssertFalse(UpdateVerifier.isAllowedHttpsUrl("http://github.com/\(repo)/releases/download/v4.6.0/app.ipa", repo: repo))
        XCTAssertFalse(UpdateVerifier.isAllowedHttpsUrl("https://evil.example.com/app.ipa", repo: repo))
    }

    func testUpdateVerifierEd25519AndAntiDowngrade() {
        let priv = Curve25519.Signing.PrivateKey()
        let pubB64 = priv.publicKey.rawRepresentation.base64EncodedString()
        let payload = Data("{\"version\":\"4.6.0\"}".utf8)
        let sig = try! priv.signature(for: payload)
        let sigB64 = sig.base64EncodedString()

        XCTAssertTrue(UpdateVerifier.verifyEd25519Signature(message: payload, signatureB64: sigB64, publicKeyB64: pubB64))
        XCTAssertFalse(UpdateVerifier.verifyEd25519Signature(message: Data("{\"version\":\"4.6.1\"}".utf8), signatureB64: sigB64, publicKeyB64: pubB64))
        XCTAssertFalse(UpdateVerifier.verifyEd25519Signature(message: payload, signatureB64: "bad-sig", publicKeyB64: pubB64))

        XCTAssertTrue(UpdateVerifier.isValidUpgrade(remoteVersion: "4.6.0", remoteBuild: 20, currentVersion: "4.5.0", currentBuild: 19))
        XCTAssertTrue(UpdateVerifier.isValidUpgrade(remoteVersion: "4.6.0", remoteBuild: 21, currentVersion: "4.6.0", currentBuild: 20))
        XCTAssertFalse(UpdateVerifier.isValidUpgrade(remoteVersion: "4.6.0", remoteBuild: 20, currentVersion: "4.6.0", currentBuild: 20))
        XCTAssertFalse(UpdateVerifier.isValidUpgrade(remoteVersion: "4.5.0", remoteBuild: 19, currentVersion: "4.6.0", currentBuild: 20))
    }

    // MARK: - v4.6.0 Direct UniFFI Core Integration Tests

    func testUniFFITypingMatcherAndAnkiImportAndUndo() throws {
        XCTAssertTrue(checkTypingAnswer(userInput: "ほうりつをまもる", expectedKanji: "法律〔法〕を守る", expectedHiragana: "ほうりつ〔ほう〕をまもる"))
        XCTAssertTrue(checkTypingAnswer(userInput: "きそく", expectedKanji: "規則〔ルール〕", expectedHiragana: "きそく〔ルール〕"))
        XCTAssertTrue(checkTypingAnswer(userInput: "しまちむら", expectedKanji: "市・町・村", expectedHiragana: "し・ちょう・そん / し・まち・むら"))
        XCTAssertFalse(checkTypingAnswer(userInput: "ちがう", expectedKanji: "規則〔ルール〕", expectedHiragana: "きそく〔ルール〕"))

        let core = try KotoJpCore.open(dbPath: ":memory:")
        let tsv = "Kanji\tHiragana\tRomaji\tHanViet\tMeaningVi\tExampleJp\tExampleVi\tTags\n" +
                  "猫\tねこ\tneko\tMIÊU\tcon mèo\t猫が好き。\tTôi thích mèo.\tKotoJP JLPT_N5\n"
        let res = try core.importAnkiTsv(tsvContent: tsv)
        XCTAssertEqual(res.cardsMerged, 1)
        XCTAssertEqual(res.cardsUpdated, 1)

        let cards = try core.getCustomVocabCards(limit: 10)
        XCTAssertEqual(cards.count, 1)
        _ = try core.submitReview(vocabId: cards[0].id, rating: .good, durationMs: 800)
        XCTAssertTrue(core.canUndoReview())
        let undoneId = try core.undoLastReview()
        XCTAssertEqual(undoneId, cards[0].id)
    }

    @MainActor
    func testViewModelInitialDefaultsAndFilters() {
        let vm = KotoViewModel()
        XCTAssertEqual(vm.selectedTab, .home)
        XCTAssertEqual(vm.dictJlptFilter, "ALL")
        vm.courseSegment = .kanji
        XCTAssertEqual(vm.courseSegment, .kanji)
        XCTAssertEqual(vm.updateState, .idle)
    }
}
