package vn.kotojp.app.data

import android.content.Context
import java.io.File
import java.time.LocalDateTime
import java.time.format.DateTimeFormatter
import java.util.Locale

object DiagnosticLogger {
    private const val MAX_LINES = 200
    private const val MAX_FILE_BYTES = 128 * 1024L
    private const val LOG_FILENAME = "kotojp-diagnostics.log"

    private val tsFormatter: DateTimeFormatter =
        DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm:ss", Locale.US)
    private val uriRe = Regex("""\b(content|file)://\S+""", RegexOption.IGNORE_CASE)
    private val unixPathRe = Regex("""(?<!\w)/(?:data|storage|sdcard|mnt|emulated|Users|home)/\S+""")
    private val winPathRe = Regex("""[A-Za-z]:\\Users\\[^\s\\]+[^\s]*""", RegexOption.IGNORE_CASE)
    private val secretParamRe = Regex("""(?i)\b(key|pin|token|passphrase)=([^\s&]+)""")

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

    internal fun redact(message: String): String =
        message
            .replace('\n', ' ')
            .replace('\r', ' ')
            .replace(uriRe) { "${it.groupValues[1]}://<redacted>" }
            .replace(unixPathRe, "<path>")
            .replace(winPathRe, "<path>")
            .replace(secretParamRe) { "${it.groupValues[1]}=<redacted>" }
            .take(400)

    fun log(tag: String, message: String) {
        val ts = LocalDateTime.now().format(tsFormatter)
        val safeMsg = redact(message)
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
