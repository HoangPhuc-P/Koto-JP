package vn.kotojp.app

import androidx.compose.ui.graphics.Color
import org.json.JSONArray
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import vn.kotojp.app.ui.theme.DarkColors
import vn.kotojp.app.ui.theme.DarkKotoSemantics
import vn.kotojp.app.ui.theme.LightColors
import vn.kotojp.app.ui.theme.LightKotoSemantics
import kotlin.math.pow

class KotoJpUnitTest {
    private fun relLuminance(color: Color): Double {
        fun lin(c: Float): Double {
            val d = c.toDouble()
            return if (d <= 0.03928) d / 12.92 else ((d + 0.055) / 1.055).pow(2.4)
        }
        return 0.2126 * lin(color.red) + 0.7152 * lin(color.green) + 0.0722 * lin(color.blue)
    }

    private fun contrastRatio(fg: Color, bg: Color): Double {
        val l1 = relLuminance(fg)
        val l2 = relLuminance(bg)
        val hi = maxOf(l1, l2)
        val lo = minOf(l1, l2)
        return (hi + 0.05) / (lo + 0.05)
    }

    @Test
    fun wcagHighContrast_actualThemeColors() {
        // Test real LightColors & DarkColors objects from Theme.kt (never hardcoded hex!)
        val aaaPairs = listOf(
            "Light onSurface/surface" to (LightColors.onSurface to LightColors.surface),
            "Light onBackground/background" to (LightColors.onBackground to LightColors.background),
            "Light onSurfaceVariant/surface" to (LightColors.onSurfaceVariant to LightColors.surface),
            "Dark onSurface/surface" to (DarkColors.onSurface to DarkColors.surface),
            "Dark onBackground/background" to (DarkColors.onBackground to DarkColors.background),
            "Dark onSurfaceVariant/surface" to (DarkColors.onSurfaceVariant to DarkColors.surface)
        )
        aaaPairs.forEach { (name, pair) ->
            val ratio = contrastRatio(pair.first, pair.second)
            assertTrue("$name expected >= 7.0:1, got $ratio", ratio >= 7.0)
        }

        val aaPlusPairs = listOf(
            "Light onPrimary/primary" to (LightColors.onPrimary to LightColors.primary),
            "Light onSecondary/secondary" to (LightColors.onSecondary to LightColors.secondary),
            "Light again pill" to (LightKotoSemantics.againFg to LightKotoSemantics.againBg),
            "Light hard pill" to (LightKotoSemantics.hardFg to LightKotoSemantics.hardBg),
            "Light good pill" to (LightKotoSemantics.goodFg to LightKotoSemantics.goodBg),
            "Light easy pill" to (LightKotoSemantics.easyFg to LightKotoSemantics.easyBg),
            "Dark accentText/surface" to (DarkKotoSemantics.accentText to DarkColors.surface),
            "Dark onPrimary/primary" to (DarkColors.onPrimary to DarkColors.primary),
            "Dark onSecondary/secondary" to (DarkColors.onSecondary to DarkColors.secondary),
            "Dark again pill" to (DarkKotoSemantics.againFg to DarkKotoSemantics.againBg),
            "Dark hard pill" to (DarkKotoSemantics.hardFg to DarkKotoSemantics.hardBg),
            "Dark good pill" to (DarkKotoSemantics.goodFg to DarkKotoSemantics.goodBg),
            "Dark easy pill" to (DarkKotoSemantics.easyFg to DarkKotoSemantics.easyBg)
        )
        aaPlusPairs.forEach { (name, pair) ->
            val ratio = contrastRatio(pair.first, pair.second)
            assertTrue("$name expected >= 5.5:1, got $ratio", ratio >= 5.5)
        }
    }

    @Test
    fun iconsAndDataset_areSynchronizedAndComplete() {
        val drawableDir = File("src/main/res/drawable")
        val requiredIcons = listOf(
            "home", "search", "layers", "book", "bar_chart", "speaker", "speaker_slow",
            "star", "star_filled", "shuffle", "sync", "sun", "moon", "check", "flame",
            "chevron_right", "chevron_down", "close", "play", "download", "upload",
            "sparkles", "target", "undo", "quiz", "app_mark",
            "qr_code", "keyboard", "history", "plus", "edit", "kanji"
        )
        requiredIcons.forEach { name ->
            val f = File(drawableDir, "ic_ui_$name.xml")
            assertTrue("Missing Android vector icon: ${f.path}", f.isFile && f.length() > 80)
        }
        val brandBadge = File(drawableDir, "ic_brand_badge.xml")
        assertTrue("Missing full-color brand badge: ${brandBadge.path}", brandBadge.isFile && brandBadge.length() > 200)

        assertTrue("Missing dict_core.json.gz", File("../../data/dict_core.json.gz").isFile)
        assertTrue("Missing kanji_joyo.json.gz", File("../../data/kanji_joyo.json.gz").isFile)

        // Private LAN IP validation check for QR Sync
        assertTrue(vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("192.168.1.20"))
        assertTrue(vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("10.0.0.5"))
        assertTrue(vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("172.16.4.2"))
        assertTrue(!vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("8.8.8.8"))
        assertTrue(!vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("127.0.0.1"))
        assertTrue(!vn.kotojp.app.sync.LanSyncClient.isPrivateIpv4("169.254.1.1"))

        val vocabFile = File("../../data/vocab_data.json.gz")
        assertTrue("Missing shared vocab_data.json.gz at ${vocabFile.absolutePath}", vocabFile.isFile)
        val vocabJson = java.util.zip.GZIPInputStream(vocabFile.inputStream()).bufferedReader(Charsets.UTF_8).use { it.readText() }
        val arr = JSONArray(vocabJson)
        assertEquals(7115, arr.length())

        val lessons = mutableSetOf<Int>()
        val titlesByLesson = mutableMapOf<Int, String>()
        val kanjis = mutableSetOf<String>()
        val levelCounts = mutableMapOf<String, Int>()
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            val lesson = obj.getInt("lesson")
            val title = obj.getString("lessonTitle")
            val kanji = obj.getString("kanji")
            val level = obj.getString("level")
            assertTrue("Unexpected level: $level", level in setOf("N5", "N4", "N3", "N2", "N1"))
            levelCounts[level] = (levelCounts[level] ?: 0) + 1
            assertTrue("Duplicate kanji: $kanji", kanjis.add(kanji))
            assertTrue("Title must not start with 'Bài ': $title", !title.startsWith("Bài "))
            assertTrue("Empty exampleJp for ${obj.getString("id")}", obj.getString("exampleJp").isNotBlank())
            assertTrue("Empty exampleVi for ${obj.getString("id")}", obj.getString("exampleVi").isNotBlank())
            val note = obj.getString("note")
            assertTrue("Robotic note found for ${obj.getString("id")}: $note", !note.startsWith("Từ vựng N"))
            lessons.add(lesson)
            val prev = titlesByLesson.putIfAbsent(lesson, title)
            if (prev != null) {
                assertEquals("Conflicting title in lesson $lesson", prev, title)
            }
        }
        assertEquals((1..238).toSet(), lessons)
        assertTrue("Expected >= 600 N5 words", (levelCounts["N5"] ?: 0) >= 600)
        assertTrue("Expected >= 550 N4 words", (levelCounts["N4"] ?: 0) >= 550)
        assertEquals(807, levelCounts["N3"])
        assertTrue("Expected >= 1500 N2 words", (levelCounts["N2"] ?: 0) >= 1500)
        assertTrue("Expected >= 3000 N1 words", (levelCounts["N1"] ?: 0) >= 3000)

        // Verify Vietnamese coverage inside compressed offline packs
        val dictJson = java.util.zip.GZIPInputStream(File("../../data/dict_core.json.gz").inputStream()).bufferedReader(Charsets.UTF_8).use { it.readText() }
        val dictArr = JSONArray(dictJson)
        var dictVi = 0
        for (i in 0 until dictArr.length()) {
            if (dictArr.getJSONObject(i).optString("meaningVi", "").isNotBlank()) dictVi++
        }
        assertTrue("Expected >= 95% Vietnamese dict coverage, got $dictVi/${dictArr.length()}", dictVi.toDouble() / dictArr.length() >= 0.95)

        val kanjiJson = java.util.zip.GZIPInputStream(File("../../data/kanji_joyo.json.gz").inputStream()).bufferedReader(Charsets.UTF_8).use { it.readText() }
        val kanjiArr = JSONArray(kanjiJson)
        assertEquals(2136, kanjiArr.length())
        var kVi = 0
        var kHv = 0
        var kKvg = 0
        for (i in 0 until kanjiArr.length()) {
            val k = kanjiArr.getJSONObject(i)
            if (k.optString("meaningVi", "").isNotBlank()) kVi++
            if (k.optString("hanviet", "").isNotBlank()) kHv++
            if (k.optString("strokePaths", "").isNotBlank()) kKvg++
        }
        assertTrue("Expected >= 2100 VI kanji, got $kVi", kVi >= 2100)
        assertTrue("Expected >= 2100 HV kanji, got $kHv", kHv >= 2100)
        assertTrue("Expected >= 2130 KanjiVG strokes, got $kKvg", kKvg >= 2130)

        val grammarFile = File("../../data/grammar_n5_n1.json.gz")
        assertTrue("Missing grammar_n5_n1.json.gz", grammarFile.isFile)
        val grammarJson = java.util.zip.GZIPInputStream(grammarFile.inputStream()).bufferedReader(Charsets.UTF_8).use { it.readText() }
        val grammarArr = JSONArray(grammarJson)
        assertTrue("Expected >= 150 grammar entries, got ${grammarArr.length()}", grammarArr.length() >= 150)
        val gLevels = mutableSetOf<String>()
        for (i in 0 until grammarArr.length()) {
            val g = grammarArr.getJSONObject(i)
            gLevels.add(g.getString("level"))
            assertTrue("Empty meaningVi in grammar", g.getString("meaningVi").isNotBlank())
        }
        assertEquals(setOf("N5", "N4", "N3", "N2", "N1"), gLevels)

        val readingFile = File("../../data/reading_n5_n1.json.gz")
        assertTrue("Missing reading_n5_n1.json.gz", readingFile.isFile)
        val readingJson = java.util.zip.GZIPInputStream(readingFile.inputStream()).bufferedReader(Charsets.UTF_8).use { it.readText() }
        val readingArr = JSONArray(readingJson)
        assertEquals(120, readingArr.length())
        val rLevels = mutableMapOf<String, Int>()
        for (i in 0 until readingArr.length()) {
            val r = readingArr.getJSONObject(i)
            val lvl = r.getString("level")
            rLevels[lvl] = (rLevels[lvl] ?: 0) + 1
            assertTrue("Empty passageJp", r.getString("passageJp").isNotBlank())
        }
        assertEquals(mapOf("N5" to 20, "N4" to 20, "N3" to 24, "N2" to 28, "N1" to 28), rLevels)
    }

    private fun relativeLuminance(rgb: Long): Double {
        fun lin(c: Double): Double = if (c <= 0.03928) c / 12.92 else Math.pow((c + 0.055) / 1.055, 2.4)
        val r = lin(((rgb shr 16) and 0xFF) / 255.0)
        val g = lin(((rgb shr 8) and 0xFF) / 255.0)
        val b = lin((rgb and 0xFF) / 255.0)
        return 0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    private fun contrastRatio(a: Long, b: Long): Double {
        val l1 = relativeLuminance(a)
        val l2 = relativeLuminance(b)
        val hi = maxOf(l1, l2)
        val lo = minOf(l1, l2)
        return (hi + 0.05) / (lo + 0.05)
    }

    @Test
    fun wcagLightAndDarkContrastAudit() {
        // Primary & secondary text on surfaces (WCAG AAA >= 7.0:1)
        val textPairs = listOf(
            "L onSurface/surface" to (0x090E1AL to 0xFFFFFFL),
            "L onSurfaceVariant/surface" to (0x1E293BL to 0xFFFFFFL),
            "D onSurface/surface" to (0xFFFFFFL to 0x111827L),
            "D onSurfaceVariant/surface" to (0xE2E8F0L to 0x111827L),
        )
        for ((name, pair) in textPairs) {
            val ratio = contrastRatio(pair.first, pair.second)
            assertTrue("$name expected >= 7.0:1, got $ratio", ratio >= 7.0)
        }
        // Interactive, buttons, accentText, accentSecondary & pills (WCAG AA+ >= 5.5:1)
        val interactivePairs = listOf(
            "L primary btn" to (0xFFFFFFL to 0x4338CAL),
            "D primary btn" to (0xFFFFFFL to 0x4F46E5L),
            "L accentText/surface" to (0x4338CAL to 0xFFFFFFL),
            "D accentText/surface" to (0x818CF8L to 0x111827L),
            "L accentSecondary/surface" to (0xBE123CL to 0xFFFFFFL),
            "D accentSecondary/surface" to (0xFB7185L to 0x111827L),
            "L again pill" to (0x991B1BL to 0xFEE2E2L),
            "D again pill" to (0xFECACAL to 0x5C1414L),
            "L good pill" to (0x064E3BL to 0xD1FAE5L),
            "D good pill" to (0xA7F3D0L to 0x064E3BL),
            "L n2 pill" to (0x78350FL to 0xFEF3C7L),
            "D n2 pill" to (0xFDE68AL to 0x5C320AL),
            "L n1 pill" to (0x881337L to 0xFFE4E6L),
            "D n1 pill" to (0xFFE4E6L to 0x6B122BL),
        )
        for ((name, pair) in interactivePairs) {
            val ratio = contrastRatio(pair.first, pair.second)
            assertTrue("$name expected >= 5.5:1, got $ratio", ratio >= 5.5)
        }
    }
}
