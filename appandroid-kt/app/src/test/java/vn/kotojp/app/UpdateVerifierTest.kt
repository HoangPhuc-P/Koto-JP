package vn.kotojp.app

import vn.kotojp.app.update.GithubAppUpdater
import vn.kotojp.app.update.UpdateVerifier
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.util.Base64

class UpdateVerifierTest {
    @Test
    fun httpsAllowlist_acceptsGithubAndRejectsUntrusted() {
        val repo = "HoangPhuc-P/Koto-JP"
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://api.github.com/repos/HoangPhuc-P/Koto-JP/releases/latest",
                repo
            )
        )
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v2.4.0/KotoJP-android.apk",
                repo
            )
        )
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://objects.githubusercontent.com/github-production-release-asset/123.apk",
                repo
            )
        )
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://release-assets.githubusercontent.com/github-production-release-asset/1495820924/c6071320-2e9a-4646-a8bb-49f691622943?sp=r&sv=2018-11-09&rsct=application%2Fvnd.android.package-archive&sig=K65xf4v%2FPAEYu41zQ%3D&response-content-type=application%2Fvnd.android.package-archive",
                repo
            )
        )
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github-releases.githubusercontent.com/1495820924/abc?response-content-type=application%2Foctet-stream&sig=ab%2Fcd%3D",
                repo
            )
        )
        assertTrue(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://raw.githubusercontent.com/HoangPhuc-P/Koto-JP/updater-metadata/latest/manifest.json",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://raw.githubusercontent.com/HoangPhuc-P/Koto-JP/main/manifest.json",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://raw.githubusercontent.com/someone/else/updater-metadata/latest/manifest.json",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "http://github.com/HoangPhuc-P/Koto-JP/releases/download/v2.4.0/KotoJP-android.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://evil.example.com/KotoJP-android.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github.com/someone/else/releases/download/v1.0.0/KotoJP-android.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://api.github.com\\@evil.example/repos/HoangPhuc-P/Koto-JP/releases/latest",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v1.0.0/%2e./evil.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v1.0.0/sub%2fevil.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v1.0.0/sub%5cevil.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github.com./HoangPhuc-P/Koto-JP/releases/download/v1.0.0/KotoJP-android.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://github.com:8443/HoangPhuc-P/Koto-JP/releases/download/v1.0.0/KotoJP-android.apk",
                repo
            )
        )
        assertFalse(
            UpdateVerifier.isAllowedHttpsUrl(
                "https://user:pass@github.com/HoangPhuc-P/Koto-JP/releases/download/v1.0.0/KotoJP-android.apk",
                repo
            )
        )
    }

    @Test
    fun upgradeValidation_enforcesAntiDowngrade() {
        assertTrue(UpdateVerifier.isValidUpgrade("2.4.1", 7, "2.4.0", 6))
        assertTrue(UpdateVerifier.isValidUpgrade("3.0.0", 11, "2.8.0", 10))
        // Android strictly requires versionCode > installedVersionCode (aligned with ApkInstaller)
        assertFalse(UpdateVerifier.isValidUpgrade("2.5.0", 6, "2.4.0", 6))
        assertFalse(UpdateVerifier.isValidUpgrade("2.4.0", 6, "2.4.0", 6))
        assertFalse(UpdateVerifier.isValidUpgrade("2.3.0", 5, "2.4.0", 6))
        assertFalse(UpdateVerifier.isValidUpgrade("invalid", 99, "2.4.0", 6))
        assertFalse(UpdateVerifier.isValidUpgrade("2.5.0", 7, "bad-cur", 6))
    }

    @Test
    fun sha256Hex_returns64CharDigest() {
        val tmp = File.createTempFile("kotojp_sha_", ".bin")
        try {
            tmp.writeBytes("hello-kotojp".toByteArray(Charsets.UTF_8))
            val digest = UpdateVerifier.sha256Hex(tmp)
            assertEquals(64, digest.length)
        } finally {
            tmp.delete()
        }
    }

    @Test
    fun embeddedBuildConfig_hasRepoAndValidPublicKey() {
        assertEquals("HoangPhuc-P/Koto-JP", BuildConfig.GITHUB_REPO)
        val raw = Base64.getDecoder().decode(BuildConfig.UPDATE_PUBLIC_KEY)
        assertEquals(32, raw.size)
    }

    @Test
    fun parseAndVerifyRelease_rejectsUnsafeTagInMetadataFallback() {
        val releaseJson = """
            {
              "tag_name": "../main",
              "body": "evil",
              "assets": []
            }
        """.trimIndent()
        try {
            GithubAppUpdater.parseAndVerifyRelease(
                releaseBody = releaseJson,
                repo = "HoangPhuc-P/Koto-JP",
                publicKeyB64 = BuildConfig.UPDATE_PUBLIC_KEY,
                currentVersionName = "2.6.0",
                currentVersionCode = 8,
                fetcher = { _, _, _ -> throw AssertionError("fetcher must not be called for unsafe tag") }
            )
            org.junit.Assert.fail("Expected IOException for unsafe tag_name")
        } catch (e: java.io.IOException) {
            assertTrue(e.message.orEmpty().contains("không hợp lệ"))
        }
    }

    @Test
    fun verifyManifestObject_rejectsWrongAppName() {
        val manifestJson = """
            {
              "schema_version": 1,
              "app": "EvilApp",
              "repo": "HoangPhuc-P/Koto-JP",
              "version": "2.7.0",
              "tag": "v2.7.0",
              "android": {
                "filename": "KotoJP-android.apk",
                "version_code": 9,
                "size": 222222,
                "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "download_url": "https://github.com/HoangPhuc-P/Koto-JP/releases/download/v2.7.0/KotoJP-android.apk"
              }
            }
        """.trimIndent()
        try {
            GithubAppUpdater.verifyManifestObject(
                manifestJson = manifestJson,
                expectedRepo = "HoangPhuc-P/Koto-JP",
                expectedTag = "v2.7.0",
                assetSizes = mapOf("KotoJP-android.apk" to 222222L),
                releaseNotesFallback = "",
                currentVersionName = "2.6.0",
                currentVersionCode = 8
            )
            org.junit.Assert.fail("Expected IOException for wrong app name")
        } catch (e: java.io.IOException) {
            assertTrue(e.message.orEmpty().contains("không hợp lệ"))
        }
    }
}
