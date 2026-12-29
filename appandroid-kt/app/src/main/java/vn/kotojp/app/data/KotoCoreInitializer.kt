package vn.kotojp.app.data

import android.content.Context
import kotlinx.coroutines.CancellationException
import uniffi.kotojp_core.KotoJpCore
import uniffi.kotojp_core.dictPackVersion
import uniffi.kotojp_core.grammarPackVersion
import uniffi.kotojp_core.readingPackVersion
import uniffi.kotojp_core.vocabDatasetVersion
import java.io.Closeable
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean

class KotoCoreLease internal constructor(
    private val releaseFn: () -> Unit
) : Closeable {
    private val closed = AtomicBoolean(false)

    fun <T> withCore(block: (KotoJpCore) -> T): T {
        if (closed.get()) {
            throw CancellationException("KotoCoreLease already closed")
        }
        return KotoCoreHolder.withAcquiredCore(block)
    }

    override fun close() {
        if (closed.compareAndSet(false, true)) {
            releaseFn()
        }
    }
}

object KotoCoreHolder {
    private val lock = Any()
    private var sharedCore: KotoJpCore? = null
    private var seeded = false
    private var refCount = 0
    private var inFlight = 0

    internal fun <T> withAcquiredCore(block: (KotoJpCore) -> T): T {
        val core = synchronized(lock) {
            val existing = sharedCore
                ?: throw CancellationException("KotoJpCore is no longer open")
            inFlight += 1
            existing
        }
        var toClose: KotoJpCore? = null
        return try {
            block(core)
        } finally {
            synchronized(lock) {
                inFlight = (inFlight - 1).coerceAtLeast(0)
                if (refCount == 0 && inFlight == 0 && sharedCore != null) {
                    toClose = sharedCore
                    sharedCore = null
                }
            }
            if (toClose != null) {
                runCatching { toClose?.close() }
            }
        }
    }

    private fun releaseLease() {
        var toClose: KotoJpCore? = null
        synchronized(lock) {
            refCount = (refCount - 1).coerceAtLeast(0)
            if (refCount == 0 && inFlight == 0 && sharedCore != null) {
                toClose = sharedCore
                sharedCore = null
            }
        }
        if (toClose != null) {
            runCatching { toClose?.close() }
        }
    }

    fun acquire(
        context: Context,
        isCancelled: () -> Boolean = { false }
    ): KotoCoreLease {
        val appContext = context.applicationContext
        DiagnosticLogger.init(appContext)
        KotoCoreInitializer.ensureNativeLoaded()
        synchronized(lock) {
            if (isCancelled()) {
                throw CancellationException("Initialization cancelled")
            }
            if (sharedCore == null) {
                val opened = KotoCoreInitializer.openLocked(appContext)
                sharedCore = opened
                seeded = false
            }
            val core = sharedCore!!
            if (!seeded) {
                try {
                    KotoCoreInitializer.seedLocked(appContext, core, isCancelled)
                    seeded = true
                } catch (t: Throwable) {
                    if (refCount == 0 && inFlight == 0) {
                        sharedCore = null
                        runCatching { core.close() }
                    }
                    throw t
                }
            }
            if (isCancelled()) {
                if (refCount == 0 && inFlight == 0) {
                    sharedCore = null
                    runCatching { core.close() }
                }
                throw CancellationException("Initialization cancelled")
            }
            refCount += 1
        }
        return KotoCoreLease(::releaseLease)
    }

    /**
     * Runs a short read/stats block for Widget or WorkManager without creating a duplicate handle
     * or seeding an uninitialized database. Returns null if no database exists yet.
     */
    fun <T> withExistingCore(
        context: Context,
        block: (KotoJpCore) -> T
    ): T? {
        val appContext = context.applicationContext
        var openedHere = false
        val core = synchronized(lock) {
            val existing = sharedCore
            if (existing != null) {
                inFlight += 1
                existing
            } else {
                val dbFile = KotoCoreInitializer.resolveDbFile(appContext)
                if (!dbFile.exists()) return null
                KotoCoreInitializer.ensureNativeLoaded()
                val opened = KotoCoreInitializer.openLocked(appContext)
                sharedCore = opened
                openedHere = true
                inFlight += 1
                opened
            }
        }
        var toClose: KotoJpCore? = null
        return try {
            block(core)
        } finally {
            synchronized(lock) {
                inFlight = (inFlight - 1).coerceAtLeast(0)
                if (openedHere && refCount == 0 && inFlight == 0 && sharedCore != null) {
                    toClose = sharedCore
                    sharedCore = null
                }
            }
            if (toClose != null) {
                runCatching { toClose?.close() }
            }
        }
    }
}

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
            val targetWal = File(context.filesDir, "$DB_NAME-wal")
            val targetShm = File(context.filesDir, "$DB_NAME-shm")
            runCatching { if (targetWal.exists()) targetWal.delete() }
            runCatching { if (targetShm.exists()) targetShm.delete() }
            if (legacyWal.exists()) {
                legacyWal.copyTo(targetWal, overwrite = true)
            }
            if (legacyShm.exists()) {
                legacyShm.copyTo(targetShm, overwrite = true)
            }
        } catch (e: Exception) {
            runCatching { tmpDb.delete() }
            runCatching { android.util.Log.w("KotoCoreInitializer", "legacyDb migrate failed", e) }
        }
    }

    internal fun openLocked(appContext: Context): KotoJpCore {
        synchronized(initLock) {
            migrateLegacyDbIfNeeded(appContext)
            val dbFile = File(appContext.filesDir, DB_NAME)
            return KotoJpCore.open(dbFile.absolutePath)
        }
    }

    internal fun seedLocked(
        appContext: Context,
        opened: KotoJpCore,
        isCancelled: () -> Boolean
    ) {
        synchronized(initLock) {
            if (isCancelled()) {
                throw CancellationException("Initialization cancelled")
            }

            val datasetVer = vocabDatasetVersion()
            if (opened.vocabCount() == 0 || opened.getSetting("vocab_dataset_version") != datasetVer) {
                val vocabGz = appContext.assets.open("vocab_data.json.gzbin").use { it.readBytes() }
                opened.importVocabJsonGzip(vocabGz)
                opened.setSetting("vocab_dataset_version", datasetVer)
            }

            val dictVer = dictPackVersion()
            if (opened.dictCount() == 0 || opened.kanjiCount() == 0 || opened.getSetting("dict_pack_version") != dictVer) {
                val dictGz = appContext.assets.open("dict_core.json.gzbin").use { it.readBytes() }
                val kanjiGz = appContext.assets.open("kanji_joyo.json.gzbin").use { it.readBytes() }
                opened.importDictionaryPackGzip(dictGz)
                opened.importKanjiPackGzip(kanjiGz)
                opened.setSetting("dict_pack_version", dictVer)
            }

            val grammarVer = grammarPackVersion()
            if (opened.grammarCount() == 0 || opened.getSetting("grammar_pack_version") != grammarVer) {
                val grammarGz = appContext.assets.open("grammar_n5_n1.json.gzbin").use { it.readBytes() }
                opened.importGrammarPackGzip(grammarGz)
                opened.setSetting("grammar_pack_version", grammarVer)
            }

            val readingVer = readingPackVersion()
            if (opened.readingCount() == 0 || opened.getSetting("reading_pack_version") != readingVer) {
                val readingGz = appContext.assets.open("reading_n5_n1.json.gzbin").use { it.readBytes() }
                opened.importReadingPackGzip(readingGz)
                opened.setSetting("reading_pack_version", readingVer)
            }
            DiagnosticLogger.log(
                "Init",
                "DB ready: vocab=${opened.vocabCount()}, dict=${opened.dictCount()}, kanji=${opened.kanjiCount()}, grammar=${opened.grammarCount()}, reading=${opened.readingCount()}"
            )
            if (isCancelled()) {
                throw CancellationException("Initialization cancelled")
            }
        }
    }

    fun openAndSeed(
        context: Context,
        isCancelled: () -> Boolean = { false }
    ): KotoCoreLease = KotoCoreHolder.acquire(context, isCancelled)
}
