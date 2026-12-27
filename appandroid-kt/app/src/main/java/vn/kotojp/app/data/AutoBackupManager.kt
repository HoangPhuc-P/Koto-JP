package vn.kotojp.app.data

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import java.io.IOException

object AutoBackupManager {
    const val AUTO_BACKUP_FILENAME = "kotojp-auto-backup.kotojp"

    fun friendlyFolderName(treeUriStr: String): String {
        if (treeUriStr.isBlank()) return ""
        return runCatching {
            val uri = Uri.parse(treeUriStr)
            val docId = DocumentsContract.getTreeDocumentId(uri)
            val tail = docId.substringAfter(':').trim('/')
            if (tail.isNotBlank()) tail else docId
        }.getOrDefault("Thư mục đã chọn")
    }

    fun writeBackupToTree(context: Context, treeUriStr: String, backupJson: String): Result<Unit> {
        return runCatching {
            val resolver = context.contentResolver
            val treeUri = Uri.parse(treeUriStr)
            val treeDocId = DocumentsContract.getTreeDocumentId(treeUri)
            val parentDocUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, treeDocId)
            val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, treeDocId)

            var targetDocUri: Uri? = null
            resolver.query(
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
                    if (idIdx >= 0 && nameIdx >= 0 && cursor.getString(nameIdx) == AUTO_BACKUP_FILENAME) {
                        val docId = cursor.getString(idIdx)
                        targetDocUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, docId)
                        break
                    }
                }
            }

            val finalUri = targetDocUri ?: DocumentsContract.createDocument(
                resolver,
                parentDocUri,
                "application/octet-stream",
                AUTO_BACKUP_FILENAME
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
    }
}
