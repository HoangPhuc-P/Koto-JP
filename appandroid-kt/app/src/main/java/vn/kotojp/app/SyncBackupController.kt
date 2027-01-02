package vn.kotojp.app

import android.app.Application
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.json.JSONObject
import vn.kotojp.app.data.AutoBackupManager
import vn.kotojp.app.data.DiagnosticLogger
import vn.kotojp.app.data.KotoRepository
import vn.kotojp.app.state.UiState
import vn.kotojp.app.sync.LanSyncClient
import vn.kotojp.app.sync.SyncQrParams
import vn.kotojp.app.worker.SrsReminderWorker
import java.util.concurrent.atomic.AtomicBoolean

internal class SyncBackupController(
    private val appProvider: () -> Application,
    private val scope: CoroutineScope,
    private val ioDispatcher: CoroutineDispatcher,
    private val skipPlatformInit: Boolean,
    private val ui: MutableStateFlow<UiState>,
    private val repoProvider: () -> KotoRepository?,
    private val reviewMutex: Mutex,
    private val activeGrammarLevelProvider: () -> String,
    private val refreshStatsOnly: (KotoRepository) -> Unit,
    private val refreshStatsAndSearch: (KotoRepository) -> Unit,
    private val updateWidgetSafe: suspend () -> Unit,
    private val reportError: (tag: String, userMessage: String?, e: Exception) -> Unit
) {
    private val cloudSyncMutex = Mutex()
    private val cloudSyncStateLock = Any()
    private var pendingForceCloudSync = false
    private val lanSyncBusy = AtomicBoolean(false)
    @Volatile
    private var lastAutoBackupAtMs = 0L
    @Volatile
    var cloudSyncPassphrase: String? = null
        private set
    private var autoBackupJob: Job? = null

    fun setAutoBackupTreeUri(treeUriStr: String) {
        ui.update {
            it.copy(
                autoBackupTreeUri = treeUriStr,
                autoBackupStatus = if (treeUriStr.isBlank()) "" else "Đang đồng bộ 2 chiều lần đầu..."
            )
        }
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                r.setSetting("auto_backup_tree_uri", treeUriStr)
                if (treeUriStr.isNotBlank()) {
                    triggerAutoBackup(r, force = true)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("setAutoBackupTreeUri", "Không thể lưu thư mục tự động sao lưu.", e)
            }
        }
    }

    fun setCloudSyncPassphrase(passphrase: String) {
        val clean = passphrase.trim().takeIf { it.isNotEmpty() }
        cloudSyncPassphrase = clean
        val encrypted = clean != null
        ui.update { it.copy(cloudSyncEncrypted = encrypted) }
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                r.setSetting("cloud_sync_encrypted", if (encrypted) "1" else "0")
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("setCloudSyncPassphrase", null, e)
            }
        }
    }

    fun syncCloudBackupNow(passphraseOverride: String? = null) {
        if (passphraseOverride != null) {
            cloudSyncPassphrase = passphraseOverride.trim().takeIf { it.isNotEmpty() }
            val enc = cloudSyncPassphrase != null
            ui.update { it.copy(cloudSyncEncrypted = enc) }
            repoProvider()?.let { r ->
                scope.launch(ioDispatcher) {
                    runCatching { r.setSetting("cloud_sync_encrypted", if (enc) "1" else "0") }
                }
            }
        }
        val r = repoProvider() ?: return
        if (ui.value.autoBackupTreeUri.isBlank()) {
            ui.update { it.copy(autoBackupStatus = "Hãy chọn thư mục đồng bộ trước.") }
            return
        }
        triggerAutoBackup(r, force = true, silentIfEncrypted = false)
    }

    fun triggerAutoBackup(
        r: KotoRepository,
        force: Boolean = false,
        silentIfEncrypted: Boolean = false
    ) {
        if (skipPlatformInit) return
        val treeUri = ui.value.autoBackupTreeUri
        if (treeUri.isBlank()) return
        val now = System.currentTimeMillis()
        if (!force && now - lastAutoBackupAtMs < AUTO_BACKUP_DEBOUNCE_MS) return
        synchronized(cloudSyncStateLock) {
            if (autoBackupJob?.isActive == true) {
                if (force) pendingForceCloudSync = true
                return
            }
            pendingForceCloudSync = false
            autoBackupJob = scope.launch(ioDispatcher) {
                cloudSyncMutex.withLock {
                    ui.update { it.copy(cloudSyncRunning = true) }
                    try {
                        while (true) {
                            val activeUri = ui.value.autoBackupTreeUri
                            if (activeUri.isBlank()) break
                            val res = AutoBackupManager.syncBackupWithTree(
                                context = appProvider(),
                                treeUriStr = activeUri,
                                repository = r,
                                passphrase = cloudSyncPassphrase
                            )
                            if (res.isSuccess) {
                                val outcome = res.getOrNull()
                                lastAutoBackupAtMs = System.currentTimeMillis()
                                val folder = AutoBackupManager.friendlyFolderName(activeUri)
                                val modeTag = if (!cloudSyncPassphrase.isNullOrBlank()) "mã hóa .enc" else "2 chiều"
                                val detail = if (outcome != null && outcome.hadRemote) {
                                    "Đã đồng bộ ($modeTag) với $folder · gộp ${outcome.cardsUpdated} thẻ, ${outcome.grammarMerged} ngữ pháp, ${outcome.readingMerged} bài đọc"
                                } else {
                                    "Đã sao lưu ($modeTag) vào $folder"
                                }
                                DiagnosticLogger.log("CloudSync", "ok hadRemote=${outcome?.hadRemote} cards=${outcome?.cardsUpdated}")
                                reloadSyncedSettingsAndUndo(r)
                                refreshStatsOnly(r)
                                ui.update { it.copy(autoBackupStatus = detail) }
                            } else {
                                val msg = res.exceptionOrNull()?.message ?: "Không thể đồng bộ thư mục sao lưu."
                                DiagnosticLogger.log("CloudSync", "failed: $msg")
                                ui.update {
                                    it.copy(
                                        autoBackupStatus = if (silentIfEncrypted && msg.contains("mã hóa")) {
                                            "Thư mục có bản sao lưu mã hóa — mở Thống kê để nhập mật khẩu đồng bộ."
                                        } else {
                                            msg
                                        }
                                    )
                                }
                                synchronized(cloudSyncStateLock) { pendingForceCloudSync = false }
                                break
                            }
                            val runAgain = synchronized(cloudSyncStateLock) {
                                val pending = pendingForceCloudSync
                                pendingForceCloudSync = false
                                pending
                            }
                            if (!runAgain) break
                        }
                    } catch (e: CancellationException) {
                        throw e
                    } catch (e: Exception) {
                        reportError("triggerAutoBackup", null, e)
                    } finally {
                        synchronized(cloudSyncStateLock) {
                            pendingForceCloudSync = false
                            autoBackupJob = null
                        }
                        ui.update { it.copy(cloudSyncRunning = false) }
                    }
                }
            }
        }
    }

    private fun reloadSyncedSettingsAndUndo(r: KotoRepository) {
        val dailyGoal = r.getSetting("daily_goal")?.toIntOrNull()?.takeIf { it > 0 } ?: 20
        val targetJlptLevel = KotoJpViewModel.normalizeTargetLevel(r.getSetting("target_jlpt_level"))
        val onboardingDone = r.getSetting("onboarding_done") == "true"
        val showRomaji = r.getSetting("show_romaji") != "false"
        val prevUi = ui.value
        val remindersEnabled = r.getSetting("reminders_enabled").let { it != "false" && it != "0" }
        val reminderHour = r.getSetting("reminder_hour")?.toIntOrNull()?.takeIf { it in 0..23 } ?: SrsReminderWorker.DEFAULT_HOUR
        val reminderMinute = r.getSetting("reminder_minute")?.toIntOrNull()?.takeIf { it in 0..59 } ?: SrsReminderWorker.DEFAULT_MINUTE
        val fsrsRetention = r.getSetting("fsrs_retention")?.toDoubleOrNull()?.takeIf { it in 0.75..0.97 } ?: 0.90
        val newCardsPerDay = r.getSetting("new_cards_per_day")?.toIntOrNull()?.takeIf { it > 0 } ?: 20
        val autoSpeakOnFlip = r.getSetting("auto_speak_on_flip") != "false"
        val advancedSrsExpanded = r.getSetting("advanced_srs_expanded").let { it == "true" || it == "1" }
        val cloudSyncEncrypted = r.getSetting("cloud_sync_encrypted").let { it == "true" || it == "1" }
        val masteredGrammar = r.listMasteredGrammarIds().toSet()
        val grammarDue = r.grammarDueCount(activeGrammarLevelProvider())
        val readingPassages = r.listReadingPassages("", 200)
        val examHistory = r.getExamHistory("", 20)
        val canUndo = r.canUndoReview()
        ui.update {
            it.copy(
                dailyGoal = dailyGoal,
                targetJlptLevel = targetJlptLevel,
                onboardingDone = onboardingDone,
                showRomaji = showRomaji,
                remindersEnabled = remindersEnabled,
                reminderHour = reminderHour,
                reminderMinute = reminderMinute,
                fsrsRetention = fsrsRetention,
                newCardsPerDay = newCardsPerDay,
                autoSpeakOnFlip = autoSpeakOnFlip,
                advancedSrsExpanded = advancedSrsExpanded,
                cloudSyncEncrypted = cloudSyncEncrypted,
                masteredGrammarIds = masteredGrammar,
                grammarDueCount = grammarDue,
                readingPassages = readingPassages,
                examHistory = examHistory,
                canUndoReview = canUndo
            )
        }
        if (!skipPlatformInit && (
                remindersEnabled != prevUi.remindersEnabled ||
                    reminderHour != prevUi.reminderHour ||
                    reminderMinute != prevUi.reminderMinute
                )
        ) {
            val app = appProvider()
            if (remindersEnabled) SrsReminderWorker.scheduleDaily(app, reminderHour, reminderMinute, replace = true)
            else SrsReminderWorker.cancelDaily(app)
        }
    }

    fun syncWithPcLan(params: SyncQrParams) {
        val r = repoProvider() ?: return
        if (!lanSyncBusy.compareAndSet(false, true)) return
        ui.update {
            it.copy(
                lanSyncRunning = true,
                backupStatus = "Đang đồng bộ bảo mật (TLS + AES-256-GCM) với PC...",
                backupIsError = false
            )
        }
        scope.launch(ioDispatcher) {
            try {
                val localJson = r.exportBackupJson()
                val mergedJson = LanSyncClient.syncWithHost(params, localJson)
                val res = cloudSyncMutex.withLock {
                    reviewMutex.withLock {
                        r.importBackupJson(mergedJson)
                    }
                }
                reloadSyncedSettingsAndUndo(r)
                refreshStatsAndSearch(r)
                updateWidgetSafe()
                triggerAutoBackup(r, force = true)
                ui.update {
                    it.copy(
                        backupStatus = "Đồng bộ QR thành công! Gộp ${res.cardsUpdated} mục, thêm ${res.logsAdded} lượt ôn.",
                        backupIsError = false
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                ui.update {
                    it.copy(
                        backupStatus = e.message ?: "Đồng bộ QR thất bại.",
                        backupIsError = true
                    )
                }
            } finally {
                lanSyncBusy.set(false)
                ui.update { it.copy(lanSyncRunning = false) }
            }
        }
    }

    suspend fun exportBackupJson(): String? = withContext(ioDispatcher) {
        repoProvider()?.exportBackupJson()
    }

    fun setBackupStatus(message: String, isError: Boolean = false) {
        ui.update { it.copy(backupStatus = message, backupIsError = isError) }
    }

    fun importAnkiTsv(tsvContent: String) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                val res = r.importAnkiTsv(tsvContent)
                    ?: throw IllegalStateException("Chưa khởi tạo cơ sở dữ liệu.")
                refreshStatsAndSearch(r)
                ui.update {
                    it.copy(
                        backupStatus = "Đã nhập ${res.cardsUpdated}/${res.cardsMerged} từ từ tệp Anki (.tsv) vào Từ của tôi!",
                        backupIsError = false
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("importAnkiTsv", null, e)
                ui.update {
                    it.copy(
                        backupStatus = "Lỗi nhập tệp Anki: ${e.message ?: "không rõ lỗi"}",
                        backupIsError = true
                    )
                }
            }
        }
    }

    fun importBackupJson(json: String) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                if (AutoBackupManager.isEncryptedContent(json)) {
                    ui.update {
                        it.copy(
                            backupStatus = "Tệp này là bản sao lưu mã hóa (.kotojp.enc). Vui lòng khôi phục qua mục Đồng bộ đám mây với mật khẩu tương ứng.",
                            backupIsError = true
                        )
                    }
                    return@launch
                }
                val isV2Backup = runCatching { JSONObject(json).has("cards") }.getOrDefault(false)
                val msg = cloudSyncMutex.withLock {
                    reviewMutex.withLock {
                        if (isV2Backup) {
                            val res = r.importBackupJson(json)
                            "Đã khôi phục ${res.cardsUpdated} thẻ và ${res.logsAdded} lượt ôn!"
                        } else {
                            val count = r.importLegacyProgressJson(json)
                            "Đã nhập tiến độ cũ ($count mục)!"
                        }
                    }
                }
                reloadSyncedSettingsAndUndo(r)
                refreshStatsAndSearch(r)
                updateWidgetSafe()
                ui.update { it.copy(backupStatus = msg, backupIsError = false) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                ui.update {
                    it.copy(
                        backupStatus = "Lỗi khôi phục: ${e.message ?: "Tệp không hợp lệ"}",
                        backupIsError = true
                    )
                }
            }
        }
    }

    fun cancel() {
        autoBackupJob?.cancel()
    }

    companion object {
        private const val AUTO_BACKUP_DEBOUNCE_MS = 30_000L
    }
}
