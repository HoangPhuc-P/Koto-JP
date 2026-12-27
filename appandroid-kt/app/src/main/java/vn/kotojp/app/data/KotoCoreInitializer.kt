package vn.kotojp.app.data

import android.content.Context
import uniffi.kotojp_core.KotoJpCore
import uniffi.kotojp_core.dictPackVersion
import uniffi.kotojp_core.grammarPackVersion
import uniffi.kotojp_core.readingPackVersion
import uniffi.kotojp_core.vocabDatasetVersion
import java.io.File

object KotoCoreInitializer {
    private const val DB_NAME = "kotojp.db"
    private const val LEGACY_DB_NAME = "nihongo.db"
    private val initLock = Any()

    @Volatile
    private var nativeLoaded = false

    fun resolveDbFile(context: Context): File {
        val newDb = File(context.filesDir, DB_NAME)
        val legacyDb = File(context.filesDir, LEGACY_DB_NAME)
        return if (newDb.exists() || !legacyDb.exists()) newDb else legacyDb
    }

    fun ensureNativeLoaded() {
        if (!nativeLoaded) {
            synchronized(initLock) {
                if (!nativeLoaded) {
                    System.loadLibrary("kotojp_core")
                    nativeLoaded = true
                }
            }
        }
    }

    fun migrateLegacyDbIfNeeded(context: Context) {
        val dbFile = File(context.filesDir, DB_NAME)
        val legacyDb = File(context.filesDir, LEGACY_DB_NAME)
        if (dbFile.exists() || !legacyDb.exists()) return
        val tmpDb = File(context.filesDir, "$DB_NAME.tmp")
        try {
            legacyDb.copyTo(tmpDb, overwrite = true)
            if (!tmpDb.renameTo(dbFile)) {
                tmpDb.copyTo(dbFile, overwrite = false)
                tmpDb.delete()
            }
            val legacyWal = File(context.filesDir, "$LEGACY_DB_NAME-wal")
            val legacyShm = File(context.filesDir, "$LEGACY_DB_NAME-shm")
            if (legacyWal.exists()) {
                legacyWal.copyTo(File(context.filesDir, "$DB_NAME-wal"), overwrite = false)
            }
            if (legacyShm.exists()) {
                legacyShm.copyTo(File(context.filesDir, "$DB_NAME-shm"), overwrite = false)
            }
        } catch (e: Exception) {
            runCatching { tmpDb.delete() }
            runCatching { android.util.Log.w("KotoCoreInitializer", "legacyDb migrate failed", e) }
        }
    }

    fun openAndSeed(
        context: Context,
        isCancelled: () -> Boolean = { false }
    ): KotoJpCore {
        val appContext = context.applicationContext
        DiagnosticLogger.init(appContext)
        ensureNativeLoaded()
        synchronized(initLock) {
            migrateLegacyDbIfNeeded(appContext)
            val dbFile = File(appContext.filesDir, DB_NAME)
            val opened = KotoJpCore.open(dbFile.absolutePath)
            if (isCancelled()) {
                runCatching { opened.close() }
                throw kotlinx.coroutines.CancellationException("Initialization cancelled")
            }

            try {
                val datasetVer = vocabDatasetVersion()
                if (opened.vocabCount() == 0 || opened.getSetting("vocab_dataset_version") != datasetVer) {
                    val vocabGz = appContext.assets.open("vocab_data.json.gz").use { it.readBytes() }
                    opened.importVocabJsonGzip(vocabGz)
                    opened.setSetting("vocab_dataset_version", datasetVer)
                }

                val dictVer = dictPackVersion()
                if (opened.dictCount() == 0 || opened.kanjiCount() == 0 || opened.getSetting("dict_pack_version") != dictVer) {
                    val dictGz = appContext.assets.open("dict_core.json.gz").use { it.readBytes() }
                    val kanjiGz = appContext.assets.open("kanji_joyo.json.gz").use { it.readBytes() }
                    opened.importDictionaryPackGzip(dictGz)
                    opened.importKanjiPackGzip(kanjiGz)
                    opened.setSetting("dict_pack_version", dictVer)
                }

                val grammarVer = grammarPackVersion()
                if (opened.grammarCount() == 0 || opened.getSetting("grammar_pack_version") != grammarVer) {
                    val grammarGz = appContext.assets.open("grammar_n5_n1.json.gz").use { it.readBytes() }
                    opened.importGrammarPackGzip(grammarGz)
                    opened.setSetting("grammar_pack_version", grammarVer)
                }

                val readingVer = readingPackVersion()
                if (opened.readingCount() == 0 || opened.getSetting("reading_pack_version") != readingVer) {
                    val readingGz = appContext.assets.open("reading_n5_n1.json.gz").use { it.readBytes() }
                    opened.importReadingPackGzip(readingGz)
                    opened.setSetting("reading_pack_version", readingVer)
                }
                DiagnosticLogger.log(
                    "Init",
                    "DB ready: vocab=${opened.vocabCount()}, dict=${opened.dictCount()}, kanji=${opened.kanjiCount()}, grammar=${opened.grammarCount()}, reading=${opened.readingCount()}"
                )
            } catch (t: Throwable) {
                runCatching { opened.close() }
                throw t
            }

            if (isCancelled()) {
                runCatching { opened.close() }
                throw kotlinx.coroutines.CancellationException("Initialization cancelled")
            }
            return opened
        }
    }
}
