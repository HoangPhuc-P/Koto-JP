package vn.kotojp.app.data

import android.content.Context
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

object DiagnosticLogger {
    private const val MAX_LINES = 200
    private const val MAX_FILE_BYTES = 128 * 1024L
    private const val LOG_FILENAME = "kotojp-diagnostics.log"

    private val lock = Any()
    private val buffer = ArrayDeque<String>()
    private var logFile: File? = null

    fun init(context: Context) {
        synchronized(lock) {
            if (logFile != null) return
            val file = File(context.applicationContext.filesDir, LOG_FILENAME)
            logFile = file
            runCatching {
                if (file.exists()) {
                    file.readLines(Charsets.UTF_8).takeLast(MAX_LINES).forEach { line ->
                        buffer.addLast(line)
                    }
                }
            }
        }
    }

    fun log(tag: String, message: String) {
        val ts = SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US).format(Date())
        // Sanitize line breaks to keep structured single-line diagnostic entries
        val safeMsg = message.replace('\n', ' ').replace('\r', ' ').take(400)
        val entry = "$ts [$tag] $safeMsg"
        synchronized(lock) {
            buffer.addLast(entry)
            while (buffer.size > MAX_LINES) {
                buffer.removeFirst()
            }
            val file = logFile
            if (file != null) {
                runCatching {
                    if (file.exists() && file.length() > MAX_FILE_BYTES) {
                        val kept = buffer.toList()
                        file.writeText(kept.joinToString("\n", postfix = "\n"), Charsets.UTF_8)
                    } else {
                        file.appendText("$entry\n", Charsets.UTF_8)
                    }
                }
            }
        }
    }

    fun exportText(headerSummary: String = ""): String {
        val snapshot = synchronized(lock) { buffer.toList() }
        return buildString {
            appendLine("=== KotoJP Diagnostic Log ===")
            if (headerSummary.isNotBlank()) {
                appendLine(headerSummary.trim())
                appendLine("---")
            }
            if (snapshot.isEmpty()) {
                appendLine("(Không có sự kiện chẩn đoán nào được ghi nhận)")
            } else {
                snapshot.forEach { appendLine(it) }
            }
        }
    }

    internal fun clearForTest() {
        synchronized(lock) {
            buffer.clear()
            logFile = null
        }
    }
}
