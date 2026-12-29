package vn.kotojp.app.data

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import uniffi.kotojp_core.CloudSyncOutcome
import java.io.IOException

object AutoBackupManager {
    const val AUTO_BACKUP_FILENAME = "kotojp-auto-backup.kotojp"
    const val AUTO_BACKUP_ENC_FILENAME = "kotojp-auto-backup.kotojp.enc"
    private const val MAX_BACKUP_READ_BYTES = 32 * 1024 * 1024

    data class RemoteBackupFile(
        val fileName: String,
        val content: String
    )

    fun resolveTargetBackupFileName(passphrase: String?): String =
        if (!passphrase.isNullOrBlank()) AUTO_BACKUP_ENC_FILENAME else AUTO_BACKUP_FILENAME

    fun isEncryptedBackupName(fileName: String): Boolean =
        fileName.endsWith(".enc", ignoreCase = true)

    fun isEncryptedContent(content: String): Boolean {
        val trimmed = content.trimStart()
        return trimmed.startsWith("KOTOENC1:") || trimmed.startsWith("KOTOENC2:")
    }

    fun friendlyFolderName(treeUriStr: String): String {
        if (treeUriStr.isBlank()) return ""
        return runCatching {
            val uri = Uri.parse(treeUriStr)
            val docId = DocumentsContract.getTreeDocumentId(uri)
            val tail = docId.substringAfter(':').trim('/')
            if (tail.isNotBlank()) tail else docId
        }.getOrDefault("Thư mục đã chọn")
    }

    /**
     * Pure 2-way merge helper testable on JVM without Android ContentResolver.
     */
    internal fun performTwoWaySync(
        readExisting: () -> RemoteBackupFile?,
        mergeAndExport: (existingContent: String?, passphrase: String?) -> CloudSyncOutcome,
        writeMerged: (targetFileName: String, mergedContent: String) -> Unit,
        passphrase: String?
    ): Result<CloudSyncOutcome> = runCatching {
        val cleanPassphrase = passphrase?.takeIf { it.isNotBlank() }
        val existing = readExisting()
        if (existing != null && isEncryptedContent(existing.content) && cleanPassphrase == null) {
            throw IOException("Bản sao lưu trên thư mục đã được mã hóa. Hãy nhập mật khẩu giải mã trước khi đồng bộ.")
        }
        val outcome = mergeAndExport(existing?.content, cleanPassphrase)
        val targetFileName = resolveTargetBackupFileName(cleanPassphrase)
        writeMerged(targetFileName, outcome.mergedContent)
        outcome
    }

    private fun findChildDocumentUri(
        context: Context,
        treeUri: Uri,
        treeDocId: String,
        fileName: String
    ): Uri? {
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, treeDocId)
        return context.contentResolver.query(
            childrenUri,
            arrayOf(
                DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                DocumentsContract.Document.COLUMN_DISPLAY_NAME
            ),
            null,
            null,
            null
        )?.use { cursor ->
            val idIdx = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
            val nameIdx = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            while (cursor.moveToNext()) {
                if (idIdx >= 0 && nameIdx >= 0 && cursor.getString(nameIdx) == fileName) {
                    val docId = cursor.getString(idIdx)
                    return@use DocumentsContract.buildDocumentUriUsingTree(treeUri, docId)
                }
            }
            null
        }
    }

    fun readBackupFromTree(
        context: Context,
        treeUriStr: String,
        fileName: String? = null
    ): Result<RemoteBackupFile?> = runCatching {
        val resolver = context.contentResolver
        val treeUri = Uri.parse(treeUriStr)
        val treeDocId = DocumentsContract.getTreeDocumentId(treeUri)
        val candidates = if (!fileName.isNullOrBlank()) {
            listOf(fileName)
        } else {
            listOf(AUTO_BACKUP_ENC_FILENAME, AUTO_BACKUP_FILENAME)
        }

        for (candidate in candidates) {
            val docUri = findChildDocumentUri(context, treeUri, treeDocId, candidate) ?: continue
            val text = resolver.openInputStream(docUri)?.use { input ->
                val out = java.io.ByteArrayOutputStream()
                val buf = ByteArray(16 * 1024)
                var total = 0
                while (true) {
                    val n = input.read(buf)
                    if (n < 0) break
                    total += n
                    if (total > MAX_BACKUP_READ_BYTES) {
                        throw IOException("Tệp sao lưu vượt quá giới hạn 32 MB.")
                    }
                    out.write(buf, 0, n)
                }
                out.toString(Charsets.UTF_8.name())
            } ?: continue
            return@runCatching RemoteBackupFile(candidate, text)
        }
        null
    }

    fun writeBackupToTree(
        context: Context,
        treeUriStr: String,
        backupJson: String,
        fileName: String = AUTO_BACKUP_FILENAME
    ): Result<Unit> = runCatching {
        val resolver = context.contentResolver
        val treeUri = Uri.parse(treeUriStr)
        val treeDocId = DocumentsContract.getTreeDocumentId(treeUri)
        val parentDocUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, treeDocId)

        val targetDocUri = findChildDocumentUri(context, treeUri, treeDocId, fileName)
        val finalUri = targetDocUri ?: DocumentsContract.createDocument(
            resolver,
            parentDocUri,
            "application/octet-stream",
            fileName
        ) ?: throw IOException("Không thể tạo tệp sao lưu trong thư mục đã chọn.")

        val bytes = backupJson.toByteArray(Charsets.UTF_8)
        val out = resolver.openOutputStream(finalUri, "wt")
            ?: resolver.openOutputStream(finalUri, "w")
            ?: throw IOException("Không thể ghi tệp sao lưu tự động.")
        out.use {
            it.write(bytes)
            it.flush()
        }
    }

    fun syncBackupWithTree(
        context: Context,
        treeUriStr: String,
        repository: KotoRepository,
        passphrase: String?
    ): Result<CloudSyncOutcome> {
        return performTwoWaySync(
            readExisting = { readBackupFromTree(context, treeUriStr).getOrThrow() },
            mergeAndExport = { existing, pass ->
                repository.mergeCloudBackupAndExport(existing, pass)
            },
            writeMerged = { targetName, content ->
                writeBackupToTree(context, treeUriStr, content, targetName).getOrThrow()
                if (targetName == AUTO_BACKUP_ENC_FILENAME) {
                    runCatching {
                        val treeUri = Uri.parse(treeUriStr)
                        val treeDocId = DocumentsContract.getTreeDocumentId(treeUri)
                        findChildDocumentUri(context, treeUri, treeDocId, AUTO_BACKUP_FILENAME)?.let { staleUri ->
                            DocumentsContract.deleteDocument(context.contentResolver, staleUri)
                        }
                    }
                }
            },
            passphrase = passphrase
        )
    }
}
