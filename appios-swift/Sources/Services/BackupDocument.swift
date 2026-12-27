import SwiftUI
import UniformTypeIdentifiers

extension UTType {
    static let kotojpBackup = UTType(exportedAs: "vn.kotojp.backup", conformingTo: .json)
}

/// SwiftUI `FileDocument` for exporting and restoring `.kotojp` backup files via iOS Files & iCloud Drive.
struct KotoBackupDocument: FileDocument {
    static var readableContentTypes: [UTType] { [.kotojpBackup, .json] }
    static var writableContentTypes: [UTType] { [.kotojpBackup] }

    var jsonText: String

    init(jsonText: String) {
        self.jsonText = jsonText
    }

    init(configuration: ReadConfiguration) throws {
        guard let data = configuration.file.regularFileContents,
              let text = String(data: data, encoding: .utf8) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        self.jsonText = text
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        let data = Data(jsonText.utf8)
        return FileWrapper(regularFileWithContents: data)
    }
}

/// SwiftUI `FileDocument` for exporting Anki-compatible `.tsv` decks via iOS Files & iCloud Drive.
struct AnkiTsvDocument: FileDocument {
    static var readableContentTypes: [UTType] { [.tabSeparatedText, .plainText] }
    static var writableContentTypes: [UTType] { [.tabSeparatedText] }

    var tsvText: String

    init(tsvText: String) {
        self.tsvText = tsvText
    }

    init(configuration: ReadConfiguration) throws {
        guard let data = configuration.file.regularFileContents,
              let text = String(data: data, encoding: .utf8) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        self.tsvText = text
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        let data = Data(tsvText.utf8)
        return FileWrapper(regularFileWithContents: data)
    }
}
