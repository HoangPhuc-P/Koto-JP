package vn.kotojp.app

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import vn.kotojp.app.sync.LanSyncClient
import java.io.ByteArrayInputStream
import java.io.File
import java.io.IOException
import java.net.InetAddress
import java.net.URL
import java.nio.file.Files
import java.nio.file.Path
import java.security.KeyStore
import java.security.MessageDigest
import java.util.Base64
import java.util.concurrent.TimeUnit
import javax.net.ssl.HostnameVerifier
import javax.net.ssl.HttpsURLConnection
import javax.net.ssl.KeyManagerFactory
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLException
import javax.net.ssl.SSLServerSocket
import kotlin.concurrent.thread

class LanSyncClientTest {
    @Test
    fun isPrivateIpv4_allowsOnlyRfc1918() {
        assertTrue(LanSyncClient.isPrivateIpv4("10.0.0.1"))
        assertTrue(LanSyncClient.isPrivateIpv4("172.16.0.5"))
        assertTrue(LanSyncClient.isPrivateIpv4("172.31.255.254"))
        assertTrue(LanSyncClient.isPrivateIpv4("192.168.1.42"))

        assertFalse(LanSyncClient.isPrivateIpv4("172.15.0.1"))
        assertFalse(LanSyncClient.isPrivateIpv4("172.32.0.1"))
        assertFalse(LanSyncClient.isPrivateIpv4("8.8.8.8"))
        assertFalse(LanSyncClient.isPrivateIpv4("127.0.0.1"))
        assertFalse(LanSyncClient.isPrivateIpv4("169.254.1.1"))
        assertFalse(LanSyncClient.isPrivateIpv4("010.0.0.1"))
        assertFalse(LanSyncClient.isPrivateIpv4("192.168.01.42"))
        assertFalse(LanSyncClient.isPrivateIpv4("not-an-ip"))
    }

    @Test
    fun parseQrUri_acceptsValidAndRejectsLeadingZerosOrInvalidParams() {
        val key = Base64.getUrlEncoder().withoutPadding().encodeToString(ByteArray(32) { 1 })
        val fp = Base64.getUrlEncoder().withoutPadding().encodeToString(ByteArray(32) { 2 })
        val valid = "kotojp://sync?ips=192.168.1.15,10.0.0.5&port=54321&key=$key&pin=042319&fp=$fp&host=MyPC"
        val parsed = LanSyncClient.parseQrUri(valid)
        assertNotNull(parsed)
        assertEquals(listOf("192.168.1.15", "10.0.0.5"), parsed?.ips)
        assertEquals(54321, parsed?.port)
        assertEquals("042319", parsed?.pin)
        assertEquals("MyPC", parsed?.host)

        // Leading-zero octets must be rejected
        assertNull(LanSyncClient.parseQrUri("kotojp://sync?ips=010.0.0.1&port=54321&key=$key&pin=042319&fp=$fp"))
        // Public IP only must be rejected
        assertNull(LanSyncClient.parseQrUri("kotojp://sync?ips=8.8.8.8&port=54321&key=$key&pin=042319&fp=$fp"))
        // Bad scheme / host / pin / port
        assertNull(LanSyncClient.parseQrUri("https://sync?ips=192.168.1.15&port=54321&key=$key&pin=042319&fp=$fp"))
        assertNull(LanSyncClient.parseQrUri("kotojp://sync?ips=192.168.1.15&port=0&key=$key&pin=042319&fp=$fp"))
        assertNull(LanSyncClient.parseQrUri("kotojp://sync?ips=192.168.1.15&port=54321&key=$key&pin=12345&fp=$fp"))
    }

    @Test
    fun decodeCertFingerprint_validatesExact32BytesBase64Url() {
        val raw = ByteArray(32) { it.toByte() }
        val encoded = Base64.getUrlEncoder().withoutPadding().encodeToString(raw)
        assertArrayEquals(raw, LanSyncClient.decodeCertFingerprint(encoded))

        assertNull(LanSyncClient.decodeCertFingerprint(""))
        assertNull(LanSyncClient.decodeCertFingerprint("abcd"))
        val shortEnc = Base64.getUrlEncoder().withoutPadding().encodeToString(ByteArray(16))
        assertNull(LanSyncClient.decodeCertFingerprint(shortEnc))
        assertNull(LanSyncClient.decodeCertFingerprint("!!!invalid!!!"))
    }

    @Test
    fun readBytesBounded_readsValidPayloadAndBlocksOversized() {
        val okBytes = ByteArray(1024) { (it % 127).toByte() }
        val read = LanSyncClient.readBytesBounded(ByteArrayInputStream(okBytes), maxBytes = 2048)
        assertArrayEquals(okBytes, read)

        val tooBig = ByteArray(5000) { 1 }
        try {
            LanSyncClient.readBytesBounded(ByteArrayInputStream(tooBig), maxBytes = 1024)
            fail("Expected IOException for oversized response")
        } catch (e: IOException) {
            assertTrue(e.message.orEmpty().contains("giới hạn an toàn"))
        }
    }

    @Test
    fun buildPinnedSslSocketFactory_createsTlsFactoryFor32BytePin() {
        val digest = MessageDigest.getInstance("SHA-256").digest("test-cert".toByteArray())
        val sf = LanSyncClient.buildPinnedSslSocketFactory(digest)
        assertNotNull(sf)
        assertTrue(sf.supportedCipherSuites.isNotEmpty())
        assertEquals(32, digest.size)
    }

    private fun withEphemeralTlsServer(bodyBytes: ByteArray, block: (port: Int, certFp: ByteArray) -> Unit) {
        val tmpDir = Files.createTempDirectory("kotojp_tls_test").toFile()
        val ksFile = File(tmpDir, "test.p12")
        val pass = "kotojp-test-pass".toCharArray()
        val keytoolName = if (System.getProperty("os.name").lowercase().contains("win")) "keytool.exe" else "keytool"
        val keytool = Path.of(System.getProperty("java.home"), "bin", keytoolName).toString()
        val proc = ProcessBuilder(
            keytool, "-genkeypair",
            "-alias", "kotojp",
            "-keyalg", "EC",
            "-groupname", "secp256r1",
            "-sigalg", "SHA256withECDSA",
            "-dname", "CN=127.0.0.1",
            "-validity", "1",
            "-storetype", "PKCS12",
            "-keystore", ksFile.absolutePath,
            "-storepass", String(pass),
            "-keypass", String(pass)
        ).redirectErrorStream(true).start()
        assertTrue("keytool timed out", proc.waitFor(20, TimeUnit.SECONDS))
        assertEquals("keytool failed: ${proc.inputStream.bufferedReader().readText()}", 0, proc.exitValue())

        val ks = KeyStore.getInstance("PKCS12")
        ksFile.inputStream().use { ks.load(it, pass) }
        val cert = ks.getCertificate("kotojp")
        val fp = MessageDigest.getInstance("SHA-256").digest(cert.encoded)
        val kmf = KeyManagerFactory.getInstance(KeyManagerFactory.getDefaultAlgorithm())
        kmf.init(ks, pass)
        val serverCtx = SSLContext.getInstance("TLS")
        serverCtx.init(kmf.keyManagers, null, null)

        val serverSocket = serverCtx.serverSocketFactory.createServerSocket(
            0, 1, InetAddress.getByName("127.0.0.1")
        ) as SSLServerSocket
        serverSocket.soTimeout = 10_000
        val srvThread = thread(isDaemon = true) {
            try {
                serverSocket.accept().use { sock ->
                    val inBuf = ByteArray(4096)
                    sock.inputStream.read(inBuf)
                    val header = "HTTP/1.1 200 OK\r\nContent-Length: ${bodyBytes.size}\r\nConnection: close\r\n\r\n"
                    sock.outputStream.write(header.toByteArray(Charsets.US_ASCII))
                    sock.outputStream.write(bodyBytes)
                    sock.outputStream.flush()
                }
            } catch (_: Exception) {
            }
        }
        try {
            block(serverSocket.localPort, fp)
        } finally {
            runCatching { serverSocket.close() }
            srvThread.join(2000)
            tmpDir.deleteRecursively()
        }
    }

    @Test
    fun pinnedTls_realHandshakeSucceedsWithMatchingPin() {
        val payload = "kotojp-tls-ok".toByteArray(Charsets.UTF_8)
        withEphemeralTlsServer(payload) { port, fp ->
            val conn = (URL("https://127.0.0.1:$port/kotojp/sync").openConnection() as HttpsURLConnection).apply {
                sslSocketFactory = LanSyncClient.buildPinnedSslSocketFactory(fp)
                hostnameVerifier = HostnameVerifier { host, _ -> host == "127.0.0.1" }
                connectTimeout = 5000
                readTimeout = 5000
            }
            try {
                assertEquals(200, conn.responseCode)
                val body = conn.inputStream.use { LanSyncClient.readBytesBounded(it) }
                assertArrayEquals(payload, body)
            } finally {
                conn.disconnect()
            }
        }
    }

    @Test
    fun pinnedTls_realHandshakeRejectsMismatchedPin() {
        val payload = "should-not-read".toByteArray(Charsets.UTF_8)
        withEphemeralTlsServer(payload) { port, fp ->
            val badFp = fp.copyOf()
            badFp[0] = (badFp[0].toInt() xor 0xFF).toByte()
            val conn = (URL("https://127.0.0.1:$port/kotojp/sync").openConnection() as HttpsURLConnection).apply {
                sslSocketFactory = LanSyncClient.buildPinnedSslSocketFactory(badFp)
                hostnameVerifier = HostnameVerifier { host, _ -> host == "127.0.0.1" }
                connectTimeout = 5000
                readTimeout = 5000
            }
            try {
                conn.responseCode
                fail("Expected SSLException for mismatched cert fingerprint")
            } catch (_: SSLException) {
                // Expected TLS pinning rejection
            } finally {
                conn.disconnect()
            }
        }
    }

    @Test
    fun pinnedTls_oversizedResponseAbortedByBoundedReader() {
        val payload = ByteArray(2500) { 'x'.code.toByte() }
        withEphemeralTlsServer(payload) { port, fp ->
            val conn = (URL("https://127.0.0.1:$port/kotojp/sync").openConnection() as HttpsURLConnection).apply {
                sslSocketFactory = LanSyncClient.buildPinnedSslSocketFactory(fp)
                hostnameVerifier = HostnameVerifier { host, _ -> host == "127.0.0.1" }
                connectTimeout = 5000
                readTimeout = 5000
            }
            try {
                assertEquals(200, conn.responseCode)
                try {
                    conn.inputStream.use { LanSyncClient.readBytesBounded(it, maxBytes = 1024) }
                    fail("Expected IOException when TLS body exceeds maxBytes")
                } catch (e: IOException) {
                    assertTrue(e.message.orEmpty().contains("giới hạn an toàn"))
                }
            } finally {
                conn.disconnect()
            }
        }
    }

    @Test
    fun syncKeyAndPinValidation_enforceExactFormats() {
        val rawKey = ByteArray(32) { (it + 3).toByte() }
        val urlKey = Base64.getUrlEncoder().withoutPadding().encodeToString(rawKey)
        val stdKey = Base64.getEncoder().encodeToString(rawKey)
        assertTrue(LanSyncClient.isValidSyncKey(urlKey))
        assertTrue(LanSyncClient.isValidSyncKey(stdKey))
        assertFalse(LanSyncClient.isValidSyncKey("a".repeat(32))) // invalid 32-byte key (decodes to 24 bytes)
        assertFalse(LanSyncClient.isValidSyncKey("!!!not-base64!!!"))

        assertTrue(LanSyncClient.isValidPin("012345"))
        assertFalse(LanSyncClient.isValidPin("12345"))
        assertFalse(LanSyncClient.isValidPin("12345a"))
    }
}
