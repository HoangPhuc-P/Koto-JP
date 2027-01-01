package vn.kotojp.app

import android.app.Application
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import vn.kotojp.app.data.KotoRepository
import vn.kotojp.app.state.UiState
import vn.kotojp.app.update.GithubAppUpdater
import vn.kotojp.app.update.UpdateCheckResult
import vn.kotojp.app.update.UpdateUiState
import java.io.File
import java.util.Locale

internal class UpdaterController(
    private val appProvider: () -> Application,
    private val scope: CoroutineScope,
    private val ioDispatcher: CoroutineDispatcher,
    private val ui: MutableStateFlow<UiState>,
    private val repoProvider: () -> KotoRepository?,
    private val reportError: (tag: String, userMessage: String?, e: Exception) -> Unit
) {
    private var updateJob: Job? = null

    fun maybeCheckPassively(r: KotoRepository) {
        if (!BuildConfig.ENABLE_SELF_UPDATER) return
        val now = System.currentTimeMillis()
        val lastCheck = r.getSetting("last_update_check_at")?.toLongOrNull() ?: 0L
        if (now - lastCheck < DAILY_UPDATE_CHECK_INTERVAL_MS) return
        if (updateJob?.isActive == true) return
        updateJob = scope.launch(ioDispatcher) {
            try {
                r.setSetting("last_update_check_at", now.toString())
                val res = GithubAppUpdater.checkLatestUpdate()
                if (res is UpdateCheckResult.Available) {
                    ui.update { it.copy(updateState = UpdateUiState.Available(res.update)) }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("passiveUpdateCheck", null, e)
            }
        }
    }

    fun checkForUpdate() {
        if (!BuildConfig.ENABLE_SELF_UPDATER) {
            ui.update { it.copy(updateState = UpdateUiState.Idle) }
            return
        }
        val cur = ui.value.updateState
        if (cur is UpdateUiState.Checking || cur is UpdateUiState.Downloading || cur is UpdateUiState.Verifying) {
            return
        }
        ui.update { it.copy(updateState = UpdateUiState.Checking) }
        updateJob?.cancel()
        updateJob = scope.launch(ioDispatcher) {
            try {
                repoProvider()?.let { r ->
                    runCatching { r.setSetting("last_update_check_at", System.currentTimeMillis().toString()) }
                }
                val res = GithubAppUpdater.checkLatestUpdate()
                ui.update {
                    it.copy(
                        updateState = when (res) {
                            is UpdateCheckResult.UpToDate -> UpdateUiState.UpToDate(res.currentVersion)
                            is UpdateCheckResult.Available -> UpdateUiState.Available(res.update)
                        }
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                ui.update {
                    it.copy(updateState = UpdateUiState.Error(e.message ?: "Không thể kiểm tra cập nhật."))
                }
            }
        }
    }

    fun downloadAndVerifyUpdate(onReadyToInstall: (File) -> Unit) {
        if (!BuildConfig.ENABLE_SELF_UPDATER) return
        val cur = ui.value.updateState
        if (cur is UpdateUiState.Downloading || cur is UpdateUiState.Verifying) return
        val available = (cur as? UpdateUiState.Available)?.update ?: return
        val totalMbStr = String.format(Locale.US, "%.1f MB", available.sizeBytes.toDouble() / (1024.0 * 1024.0))
        ui.update {
            it.copy(
                updateState = UpdateUiState.Downloading(
                    progress = 0f,
                    progressText = "0.0 / $totalMbStr",
                    stageText = "Đang tải phiên bản v${available.versionName}..."
                )
            )
        }
        updateJob?.cancel()
        updateJob = scope.launch(ioDispatcher) {
            val activeJob = currentCoroutineContext()[Job]
            try {
                val apkFile = GithubAppUpdater.downloadAndVerifyApk(
                    context = appProvider(),
                    update = available,
                    onProgress = { read, total ->
                        val ratio = if (total > 0L) (read.toFloat() / total.toFloat()).coerceIn(0f, 1f) else 0f
                        val readMb = read.toDouble() / (1024.0 * 1024.0)
                        val totalMb = total.toDouble() / (1024.0 * 1024.0)
                        ui.update {
                            it.copy(
                                updateState = UpdateUiState.Downloading(
                                    progress = ratio,
                                    progressText = String.format(Locale.US, "%.1f / %.1f MB", readMb, totalMb),
                                    stageText = "Đang tải phiên bản v${available.versionName}..."
                                )
                            )
                        }
                    },
                    onStage = { stage ->
                        ui.update { it.copy(updateState = UpdateUiState.Verifying(stage)) }
                    },
                    isCancelled = { activeJob?.isActive == false }
                )
                ui.update { it.copy(updateState = UpdateUiState.Available(available)) }
                withContext(Dispatchers.Main) {
                    onReadyToInstall(apkFile)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                ui.update {
                    it.copy(updateState = UpdateUiState.Error(e.message ?: "Không thể tải bản cập nhật."))
                }
            }
        }
    }

    fun cancel() {
        updateJob?.cancel()
    }

    companion object {
        private const val DAILY_UPDATE_CHECK_INTERVAL_MS = 24L * 60L * 60L * 1000L
    }
}
