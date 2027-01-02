package vn.kotojp.app.ui.screens

import android.Manifest
import android.content.Intent
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TimePicker
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.privacyPolicyViText
import uniffi.kotojp_core.thirdPartyLicensesText
import vn.kotojp.app.BuildConfig
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.data.AutoBackupManager
import vn.kotojp.app.state.UiState
import vn.kotojp.app.ui.components.Heatmap30Days
import vn.kotojp.app.ui.components.QrScannerSheet
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder
import vn.kotojp.app.update.ApkInstaller
import vn.kotojp.app.update.UpdateUiState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.ui.draw.clip
import uniffi.kotojp_core.DailyStat
import uniffi.kotojp_core.ExamHistoryRecord
import uniffi.kotojp_core.LevelProgressSummary
import uniffi.kotojp_core.MaturityStats
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale


internal const val MAX_BACKUP_IMPORT_BYTES = 32 * 1024 * 1024

@OptIn(ExperimentalLayoutApi::class, ExperimentalMaterial3Api::class)
@Composable
fun StatsScreen(
    state: UiState,
    vm: KotoJpViewModel,
    onPracticeLeeches: () -> Unit,
    onOpenWordInDict: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    var pendingInstallResume by rememberSaveable { mutableStateOf(false) }
    var showInstallPermDialog by remember { mutableStateOf(false) }
    var showQrScanner by remember { mutableStateOf(false) }
    var showTimePickerDialog by remember { mutableStateOf(false) }
    var showAboutLegalSheet by remember { mutableStateOf(false) }
    var passphraseDraft by remember { mutableStateOf("") }
    val context = LocalContext.current
    val appContext = remember(context) { context.applicationContext }
    val scope = rememberCoroutineScope()
    val kotoColors = LocalKotoColors.current

    val startApkDownloadAndInstall: () -> Unit = {
        vm.downloadAndVerifyUpdate { apkFile ->
            try {
                appContext.startActivity(ApkInstaller.buildInstallApkIntent(appContext, apkFile))
            } catch (e: Exception) {
                runCatching { android.util.Log.w("StatsScreen", "launch APK installer failed", e) }
                vm.setBackupStatus("Không thể mở trình cài đặt bản cập nhật trên điện thoại.", isError = true)
            }
        }
    }

    val installPermLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.StartActivityForResult()
    ) {
        if (pendingInstallResume && ApkInstaller.canInstallPackages(appContext)) {
            startApkDownloadAndInstall()
        }
        pendingInstallResume = false
    }

    val notifPermLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission()
    ) { granted ->
        vm.setRemindersEnabled(granted)
    }

    val exportBackupLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("application/octet-stream")
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val json = vm.exportBackupJson() ?: return@launch
                withContext(Dispatchers.IO) {
                    appContext.contentResolver.openOutputStream(uri)?.use { out ->
                        out.write(json.toByteArray(Charsets.UTF_8))
                    } ?: throw java.io.IOException("Không thể mở tệp để ghi sao lưu.")
                }
                vm.setBackupStatus("Đã lưu bản sao lưu thành công!", isError = false)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                vm.setBackupStatus("Lỗi xuất sao lưu: ${e.message}", isError = true)
            }
        }
    }

    val exportAnkiLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("text/tab-separated-values")
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val lvl = when (state.targetJlptLevel) {
                    "N5", "N4", "N3", "N2", "N1" -> state.targetJlptLevel
                    else -> ""
                }
                val tsv = vm.exportAnkiTsv(lvl, -1) ?: return@launch
                withContext(Dispatchers.IO) {
                    appContext.contentResolver.openOutputStream(uri)?.use { out ->
                        out.write(tsv.toByteArray(Charsets.UTF_8))
                    } ?: throw java.io.IOException("Không thể mở tệp để xuất Anki.")
                }
                vm.setBackupStatus("Đã xuất tệp thẻ Anki (.tsv) thành công!", isError = false)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                vm.setBackupStatus("Lỗi xuất Anki: ${e.message}", isError = true)
            }
        }
    }

    val exportDiagLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("text/plain")
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val text = vm.buildDiagnosticLogExport()
                withContext(Dispatchers.IO) {
                    appContext.contentResolver.openOutputStream(uri)?.use { out ->
                        out.write(text.toByteArray(Charsets.UTF_8))
                    } ?: throw java.io.IOException("Không thể mở tệp xuất nhật ký chẩn đoán.")
                }
                vm.setBackupStatus("Đã xuất nhật ký chẩn đoán!", isError = false)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                vm.setBackupStatus("Lỗi xuất nhật ký: ${e.message}", isError = true)
            }
        }
    }

    val autoBackupFolderLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocumentTree()
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        runCatching {
            val flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
            appContext.contentResolver.takePersistableUriPermission(uri, flags)
        }
        vm.setAutoBackupTreeUri(uri.toString())
    }

    val importBackupLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument()
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val text = withContext(Dispatchers.IO) {
                    appContext.contentResolver.openInputStream(uri)?.use { input ->
                        val out = java.io.ByteArrayOutputStream()
                        val buf = ByteArray(16 * 1024)
                        var total = 0
                        while (true) {
                            val n = input.read(buf)
                            if (n < 0) break
                            total += n
                            if (total > MAX_BACKUP_IMPORT_BYTES) {
                                throw java.io.IOException("Tệp sao lưu quá lớn (tối đa 32 MB).")
                            }
                            out.write(buf, 0, n)
                        }
                        String(out.toByteArray(), Charsets.UTF_8)
                    } ?: throw java.io.IOException("Không thể mở tệp sao lưu.")
                }
                vm.importBackupJson(text)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                vm.setBackupStatus("Lỗi đọc tệp sao lưu: ${e.message}", isError = true)
            }
        }
    }

    Column(
        modifier = modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        OverviewAndMasteryCards(state = state)
        SettingsAndLeechCards(
            state = state,
            vm = vm,
            onPracticeLeeches = onPracticeLeeches,
            onOpenWordInDict = onOpenWordInDict,
            onShowTimePicker = { showTimePickerDialog = true },
            onRequestNotifPermission = { notifPermLauncher.launch(Manifest.permission.POST_NOTIFICATIONS) }
        )
        SyncBackupUpdateAndAboutCards(
            state = state,
            vm = vm,
            passphraseDraft = passphraseDraft,
            onPassphraseChange = { passphraseDraft = it },
            onShowQrScanner = { showQrScanner = true },
            onExportBackup = { exportBackupLauncher.launch("kotojp_backup.kotojp") },
            onImportBackup = { importBackupLauncher.launch(arrayOf("*/*")) },
            onExportAnki = {
                val suffix = state.targetJlptLevel.lowercase(Locale.ROOT)
                exportAnkiLauncher.launch("kotojp_anki_$suffix.tsv")
            },
            onPickAutoBackupFolder = { autoBackupFolderLauncher.launch(null) },
            onStartUpdate = {
                if (ApkInstaller.canInstallPackages(appContext)) {
                    startApkDownloadAndInstall()
                } else {
                    pendingInstallResume = true
                    showInstallPermDialog = true
                }
            },
            onShowAboutLegal = { showAboutLegalSheet = true },
            onExportDiag = { exportDiagLauncher.launch("kotojp-diagnostics.log") }
        )
    }

    if (showAboutLegalSheet) {
        val licensesText = remember { thirdPartyLicensesText() }
        val privacyText = remember { privacyPolicyViText() }
        ModalBottomSheet(
            onDismissRequest = { showAboutLegalSheet = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 20.dp, vertical = 12.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Text("Giới thiệu, Giấy phép & Quyền riêng tư", fontSize = 18.sp, fontWeight = FontWeight.ExtraBold)
                Text("Chính sách quyền riêng tư", fontSize = 14.5.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                Text(privacyText, fontSize = 12.5.sp, lineHeight = 19.sp)
                HorizontalDivider()
                Text("Giấy phép mã nguồn mở & Dữ liệu", fontSize = 14.5.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                Text(licensesText, fontSize = 12.sp, lineHeight = 18.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Button(
                    onClick = { exportDiagLauncher.launch("kotojp-diagnostics.log") },
                    modifier = Modifier.fillMaxWidth().heightIn(min = 46.dp)
                ) {
                    Text("Xuất nhật ký chẩn đoán")
                }
                OutlinedButton(
                    onClick = { showAboutLegalSheet = false },
                    modifier = Modifier.fillMaxWidth().heightIn(min = 46.dp)
                ) {
                    Text("Đóng")
                }
                Spacer(Modifier.height(12.dp))
            }
        }
    }

    if (showTimePickerDialog) {
        val pickerState = rememberTimePickerState(
            initialHour = state.reminderHour,
            initialMinute = state.reminderMinute,
            is24Hour = true
        )
        AlertDialog(
            onDismissRequest = { showTimePickerDialog = false },
            title = { Text("Chọn giờ nhắc ôn hàng ngày") },
            text = { TimePicker(state = pickerState) },
            confirmButton = {
                Button(onClick = {
                    vm.setReminderTime(pickerState.hour, pickerState.minute)
                    showTimePickerDialog = false
                }) {
                    Text("Lưu")
                }
            },
            dismissButton = {
                TextButton(onClick = { showTimePickerDialog = false }) {
                    Text("Hủy")
                }
            }
        )
    }

    if (showQrScanner) {
        QrScannerSheet(
            onParamsReady = { params -> vm.syncWithPcLan(params) },
            onDismiss = { showQrScanner = false }
        )
    }

    if (showInstallPermDialog) {
        AlertDialog(
            onDismissRequest = {
                showInstallPermDialog = false
                pendingInstallResume = false
            },
            title = { Text("Cho phép KotoJP cài bản cập nhật") },
            text = {
                Text("Hãy bật quyền cho phép cài đặt bản cập nhật trong phần Cài đặt của điện thoại (chỉ cần bật một lần).")
            },
            confirmButton = {
                Button(onClick = {
                    showInstallPermDialog = false
                    installPermLauncher.launch(ApkInstaller.buildInstallPermissionIntent(appContext))
                }) {
                    Text("Mở cài đặt quyền")
                }
            },
            dismissButton = {
                TextButton(onClick = {
                    showInstallPermDialog = false
                    pendingInstallResume = false
                }) {
                    Text("Để sau")
                }
            }
        )
    }
}

