package vn.kotojp.app.update

import java.io.File
import java.net.URI
import java.security.MessageDigest

object UpdateVerifier {
    private val ALLOWED_HOSTS = setOf(
        "api.github.com",
        "github.com",
        "raw.githubusercontent.com",
        "objects.githubusercontent.com",
        "release-assets.githubusercontent.com"
    )

    fun isAllowedHttpsUrl(urlStr: String, repo: String): Boolean {
        return try {
            val trimmed = urlStr.trim()
            if (trimmed.isEmpty() || trimmed.contains('\\')) return false
            val lowerRaw = trimmed.lowercase()
            if (lowerRaw.contains("%2e") || lowerRaw.contains("%2f") || lowerRaw.contains("%5c")) {
                return false
            }
            val uri = URI(trimmed)
            if (!uri.scheme.equals("https", ignoreCase = true)) return false
            if (!uri.rawUserInfo.isNullOrEmpty() || !uri.userInfo.isNullOrEmpty()) return false
            if (uri.port != -1 && uri.port != 443) return false
            val rawHost = uri.host ?: return false
            if (rawHost.endsWith('.')) return false
            val host = rawHost.lowercase()
            if (host !in ALLOWED_HOSTS) return false
            val rawPath = uri.rawPath ?: return false
            val lowerPath = rawPath.lowercase()
            if (lowerPath.contains("..") || lowerPath.contains("%2e") || lowerPath.contains("%2f") || lowerPath.contains("%5c")) {
                return false
            }
            val normalizedRepo = repo.trim().lowercase()
            when (host) {
                "api.github.com" -> if (!lowerPath.startsWith("/repos/$normalizedRepo/")) return false
                "github.com" -> if (!lowerPath.startsWith("/$normalizedRepo/releases/download/")) return false
                "raw.githubusercontent.com" -> if (!lowerPath.startsWith("/$normalizedRepo/updater-metadata/")) return false
            }
            true
        } catch (_: Exception) {
            false
        }
    }

    fun verifyEd25519Signature(
        messageBytes: ByteArray,
        signatureB64: String,
        publicKeyB64: String
    ): Boolean = Ed25519Verifier.verify(messageBytes, signatureB64, publicKeyB64)

    fun sha256Hex(file: File): String {
        val digest = MessageDigest.getInstance("SHA-256")
        val buf = ByteArray(16 * 1024)
        file.inputStream().use { input ->
            while (true) {
                val n = input.read(buf)
                if (n <= 0) break
                digest.update(buf, 0, n)
            }
        }
        return digest.digest().joinToString("") { "%02x".format(it) }
    }

    fun compareSemver(a: String, b: String): Int {
        val pa = parseSemverTriple(a) ?: return 0
        val pb = parseSemverTriple(b) ?: return 0
        for (i in 0..2) {
            if (pa[i] != pb[i]) return pa[i].compareTo(pb[i])
        }
        return 0
    }

    fun parseSemverTriple(raw: String): IntArray? {
        val clean = raw.trim().removePrefix("v").removePrefix("V")
        val parts = clean.split('.')
        if (parts.size != 3) return null
        val nums = IntArray(3)
        for (i in 0..2) {
            val n = parts[i].toIntOrNull() ?: return null
            if (n < 0) return null
            nums[i] = n
        }
        return nums
    }

    /**
     * Strict monotonic Android upgrade check aligned with ApkInstaller.verifyDownloadedApk:
     * requires BOTH strictly greater versionCode AND non-decreasing semver.
     */
    fun isValidUpgrade(
        remoteVersion: String,
        remoteVersionCode: Int,
        currentVersion: String,
        currentVersionCode: Int
    ): Boolean {
        if (parseSemverTriple(remoteVersion) == null || parseSemverTriple(currentVersion) == null) return false
        if (remoteVersionCode <= currentVersionCode) return false
        return compareSemver(remoteVersion, currentVersion) >= 0
    }
}
