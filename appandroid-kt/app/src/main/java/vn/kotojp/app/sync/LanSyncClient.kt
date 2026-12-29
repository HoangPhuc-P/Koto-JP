package vn.kotojp.app.sync

import android.annotation.SuppressLint
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.decryptSyncPayload
import uniffi.kotojp_core.encryptSyncPayload
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.Socket
import java.net.URI
import java.net.URL
import java.net.URLDecoder
import java.security.MessageDigest
import java.security.SecureRandom
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import java.util.Base64
import javax.net.ssl.HostnameVerifier
import javax.net.ssl.HttpsURLConnection
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLSocket
import javax.net.ssl.SSLSocketFactory
import javax.net.ssl.X509TrustManager

data class SyncQrParams(
    val ips: List<String>,
    val port: Int,
    val keyB64: String,
    val pin: String,
    val certFpB64: String,
    val host: String
)

object LanSyncClient {
    private const val CONNECT_TIMEOUT_MS = 3000
    private const val READ_TIMEOUT_MS = 12000
    internal class HttpClientError(val statusCode: Int, message: String) : IOException(message)

    internal const val MAX_SYNC_RESPONSE_BYTES = 16 * 1024 * 1024

    fun isPrivateIpv4(ip: String): Boolean {
        val parts = ip.trim().split('.')
        if (parts.size != 4) return false
        for (part in parts) {
            if (part.isEmpty() || !part.all { it in '0'..'9' }) return false
            if (part.length > 1 && part.startsWith('0')) return false
        }
        val octets = parts.map { it.toIntOrNull() ?: return false }
        if (octets.any { it < 0 || it > 255 }) return false
        val a = octets[0]
        val b = octets[1]
        return a == 10 || (a == 172 && b in 16..31) || (a == 192 && b == 168)
    }

    internal fun decodeCertFingerprint(fpB64: String): ByteArray? {
        return try {
            val clean = fpB64.trim()
            if (clean.isEmpty()) return null
            val bytes = Base64.getUrlDecoder().decode(clean)
            if (bytes.size == 32) bytes else null
        } catch (_: Exception) {
            null
        }
    }

    internal fun readBytesBounded(input: InputStream, maxBytes: Int = MAX_SYNC_RESPONSE_BYTES): ByteArray {
        val out = ByteArrayOutputStream()
        val buf = ByteArray(16 * 1024)
        var total = 0
        while (true) {
            val n = input.read(buf)
            if (n < 0) break
            total += n
            if (total > maxBytes) {
                throw IOException("Gói dữ liệu đồng bộ vượt quá giới hạn an toàn (${maxBytes / (1024 * 1024)} MB).")
            }
            out.write(buf, 0, n)
        }
        return out.toByteArray()
    }

    /**
     * Build a TLS socket factory strictly pinned to the exact 32-byte SHA-256 leaf certificate
     * fingerprint scanned out-of-band from the PC's QR code.
     */
    @SuppressLint("CustomX509TrustManager")
    internal fun buildPinnedSslSocketFactory(expectedFpBytes: ByteArray): SSLSocketFactory {
        val trustManager = object : X509TrustManager {
            override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) {
                throw CertificateException("Client auth not used")
            }

            override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
                if (chain.isNullOrEmpty()) {
                    throw CertificateException("Thiếu chứng chỉ TLS từ PC.")
                }
                val digest = MessageDigest.getInstance("SHA-256").digest(chain[0].encoded)
                if (!MessageDigest.isEqual(digest, expectedFpBytes)) {
                    throw CertificateException("Chứng chỉ TLS của PC không khớp mã QR.")
                }
            }

            override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
        }
        val sslContext = SSLContext.getInstance("TLS")
        sslContext.init(null, arrayOf(trustManager), SecureRandom())
        val delegate = sslContext.socketFactory
        return object : SSLSocketFactory() {
            private fun restrict(socket: Socket): Socket {
                if (socket is SSLSocket) {
                    val allowed = socket.supportedProtocols.filter { it == "TLSv1.2" || it == "TLSv1.3" }
                    if (allowed.isNotEmpty()) {
                        socket.enabledProtocols = allowed.toTypedArray()
                    }
                }
                return socket
            }

            override fun getDefaultCipherSuites(): Array<String> = delegate.defaultCipherSuites
            override fun getSupportedCipherSuites(): Array<String> = delegate.supportedCipherSuites
            override fun createSocket(s: Socket?, host: String?, port: Int, autoClose: Boolean): Socket =
                restrict(delegate.createSocket(s, host, port, autoClose))
            override fun createSocket(host: String?, port: Int): Socket =
                restrict(delegate.createSocket(host, port))
            override fun createSocket(host: String?, port: Int, localHost: InetAddress?, localPort: Int): Socket =
                restrict(delegate.createSocket(host, port, localHost, localPort))
            override fun createSocket(host: InetAddress?, port: Int): Socket =
                restrict(delegate.createSocket(host, port))
            override fun createSocket(address: InetAddress?, port: Int, localAddress: InetAddress?, localPort: Int): Socket =
                restrict(delegate.createSocket(address, port, localAddress, localPort))
        }
    }

    private fun parseQueryParams(rawQuery: String?): Map<String, String> {
        if (rawQuery.isNullOrEmpty()) return emptyMap()
        val result = mutableMapOf<String, String>()
        for (pair in rawQuery.split('&')) {
            if (pair.isEmpty()) continue
            val eqIdx = pair.indexOf('=')
            val key = if (eqIdx >= 0) pair.substring(0, eqIdx) else pair
            val value = if (eqIdx >= 0) pair.substring(eqIdx + 1) else ""
            val decodedKey = URLDecoder.decode(key, Charsets.UTF_8.name())
            val decodedValue = URLDecoder.decode(value, Charsets.UTF_8.name())
            result.putIfAbsent(decodedKey, decodedValue)
        }
        return result
    }

    internal fun isValidSyncKey(keyB64: String): Boolean {
        val clean = keyB64.trim()
        if (clean.length < 32) return false
        val urlBytes = runCatching { Base64.getUrlDecoder().decode(clean) }.getOrNull()
        if (urlBytes != null && urlBytes.size == 32) return true
        val stdBytes = runCatching { Base64.getDecoder().decode(clean) }.getOrNull()
        return stdBytes != null && stdBytes.size == 32
    }

    internal fun isValidPin(pin: String): Boolean =
        pin.length == 6 && pin.all { it in '0'..'9' }

    fun parseQrUri(raw: String): SyncQrParams? {
        return try {
            val uri = URI(raw.trim())
            if (uri.scheme != "kotojp" || uri.host != "sync") return null
            val query = parseQueryParams(uri.rawQuery)
            val ips = (query["ips"] ?: "")
                .split(',')
                .map { it.trim() }
                .filter { isPrivateIpv4(it) }
            val port = query["port"]?.toIntOrNull() ?: return null
            val key = query["key"]?.trim().orEmpty()
            val pin = query["pin"]?.trim().orEmpty()
            val fp = query["fp"]?.trim().orEmpty()
            val host = query["host"]?.trim().orEmpty()
            if (
                ips.isEmpty() ||
                port !in 1..65535 ||
                !isValidSyncKey(key) ||
                !isValidPin(pin) ||
                decodeCertFingerprint(fp) == null
            ) {
                null
            } else {
                SyncQrParams(ips, port, key, pin, fp, host)
            }
        } catch (_: Exception) {
            null
        }
    }

    /**
     * Perform pinned-TLS + AES-256-GCM encrypted 2-way LAN sync with the PC host.
     * Returns the merged backup JSON received back from PC.
     */
    suspend fun syncWithHost(
        params: SyncQrParams,
        localBackupJson: String,
        allowLoopback: Boolean = false
    ): String =
        withContext(Dispatchers.IO) {
            val fpBytes = decodeCertFingerprint(params.certFpB64)
                ?: throw IOException("Mã QR thiếu mã xác thực TLS (hãy cập nhật KotoJP PC lên bản mới).")
            val socketFactory = buildPinnedSslSocketFactory(fpBytes)
            val encrypted = encryptSyncPayload(localBackupJson, params.keyB64)
            var lastErr: Exception? = null

            for (ip in params.ips) {
                val allowed = isPrivateIpv4(ip) || (allowLoopback && ip == "127.0.0.1")
                if (!allowed) continue
                var conn: HttpsURLConnection? = null
                try {
                    val url = URL("https://$ip:${params.port}/kotojp/sync")
                    conn = (url.openConnection() as HttpsURLConnection).apply {
                        instanceFollowRedirects = false
                        sslSocketFactory = socketFactory
                        hostnameVerifier = HostnameVerifier { host, _ ->
                            host == ip
                        }
                        requestMethod = "POST"
                        connectTimeout = CONNECT_TIMEOUT_MS
                        readTimeout = READ_TIMEOUT_MS
                        doOutput = true
                        setRequestProperty("Content-Type", "application/octet-stream")
                        setRequestProperty("X-KotoJP-Pin", params.pin)
                        setFixedLengthStreamingMode(encrypted.size)
                    }
                    conn.outputStream.use { it.write(encrypted) }
                    val code = conn.responseCode
                    if (code != HttpURLConnection.HTTP_OK) {
                        runCatching { conn.errorStream?.close() }
                        val errMsg = "PC trả về mã lỗi HTTP $code"
                        if (code in 400..499) {
                            throw HttpClientError(code, errMsg)
                        }
                        throw IOException(errMsg)
                    }
                    val respBytes = conn.inputStream.use { readBytesBounded(it) }
                    return@withContext decryptSyncPayload(respBytes, params.keyB64)
                } catch (e: CancellationException) {
                    throw e
                } catch (e: HttpClientError) {
                    throw e
                } catch (e: Exception) {
                    lastErr = e
                } finally {
                    conn?.disconnect()
                }
            }

            throw IOException(
                "Không thể kết nối PC (${params.ips.joinToString(", ")}:${params.port}). Hãy chắc chắn điện thoại và PC cùng Wi-Fi và dùng mã QR mới nhất. Chi tiết: ${lastErr?.message ?: "timeout"}"
            )
        }
}
