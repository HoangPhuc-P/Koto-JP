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

private val STATS_GOAL_OPTIONS = listOf(10, 20, 30)
private const val MAX_BACKUP_IMPORT_BYTES = 32 * 1024 * 1024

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
        // 1. Sole 30-day Heatmap location + 14-day Forecast + Maturity (matches PC!)
        state.stats?.let { st ->
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(16.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Biểu đồ chuyên cần 30 ngày", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    Heatmap30Days(st.heatmap30d)
                }
            }
        }

        if (state.forecast14d.isNotEmpty()) {
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(16.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Dự báo ôn tập 14 ngày tới", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    Forecast14DaysChart(state.forecast14d)
                }
            }
        }

        state.maturity?.let { mat ->
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(16.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Mức độ thành thạo", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    MaturityBar(mat)
                }
            }
        }

        if (state.allLevelProgress.isNotEmpty()) {
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(16.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Bản đồ làm chủ JLPT N5 → N1", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    state.allLevelProgress.forEachIndexed { idx, lp ->
                        LevelMasteryRow(lp)
                        if (idx < state.allLevelProgress.lastIndex) HorizontalDivider()
                    }
                }
            }
        }

        if (state.examHistory.isNotEmpty()) {
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(16.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("Lịch sử Thi thử gần đây", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    state.examHistory.take(10).forEachIndexed { idx, rec ->
                        ExamHistoryRow(rec)
                        if (idx < minOf(state.examHistory.size, 10) - 1) HorizontalDivider()
                    }
                }
            }
        }

        // 2. Study Settings (Target JLPT + Daily Goal + Reminder Time + Romaji)
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Cài đặt học tập", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                Text("Trình độ mục tiêu", fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    TARGET_LEVEL_OPTIONS.forEach { (code, lbl) ->
                        FilterChip(
                            selected = state.targetJlptLevel == code,
                            onClick = { vm.setTargetJlptLevel(code) },
                            label = { Text(lbl, fontSize = 12.sp, maxLines = 1, softWrap = false) }
                        )
                    }
                }
                HorizontalDivider()
                Text("Mục tiêu mỗi ngày", fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    STATS_GOAL_OPTIONS.forEach { g ->
                        FilterChip(
                            selected = state.dailyGoal == g,
                            onClick = { vm.setDailyGoal(g) },
                            label = { Text("$g thẻ/ngày", maxLines = 1, softWrap = false) }
                        )
                    }
                }
                HorizontalDivider()
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { vm.toggleAdvancedSrsExpanded() }
                        .padding(vertical = 4.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        "Cài đặt SRS nâng cao",
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 14.sp,
                        color = kotoColors.accentText
                    )
                    Icon(
                        painterResource(if (state.advancedSrsExpanded) R.drawable.ic_ui_chevron_down else R.drawable.ic_ui_chevron_right),
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                        tint = kotoColors.accentText
                    )
                }
                if (state.advancedSrsExpanded) {
                    Text("Tỉ lệ ghi nhớ mục tiêu (Lịch ôn thông minh)", fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf(0.85 to "85% · Nhẹ", 0.90 to "90% · Chuẩn", 0.95 to "95% · Chặt").forEach { (r, lbl) ->
                            FilterChip(
                                selected = kotlin.math.abs(state.fsrsRetention - r) < 0.01,
                                onClick = { vm.setFsrsRetention(r) },
                                label = { Text(lbl, maxLines = 1, softWrap = false) }
                            )
                        }
                    }
                    Text("Số thẻ mới mỗi phiên", fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf(10, 20, 30).forEach { n ->
                            FilterChip(
                                selected = state.newCardsPerDay == n,
                                onClick = { vm.setNewCardsPerDay(n) },
                                label = { Text("$n thẻ mới", maxLines = 1, softWrap = false) }
                            )
                        }
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text("Hiển thị phiên âm chữ cái (Romaji)", fontWeight = FontWeight.Medium, fontSize = 14.sp)
                        Switch(checked = state.showRomaji, onCheckedChange = { vm.toggleShowRomaji() })
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text("Tự phát âm khi lật thẻ", fontWeight = FontWeight.Medium, fontSize = 14.sp)
                        Switch(checked = state.autoSpeakOnFlip, onCheckedChange = { vm.toggleAutoSpeakOnFlip() })
                    }
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                        Text("Nhắc ôn hàng ngày", fontWeight = FontWeight.Medium, fontSize = 14.sp)
                        Text("Gửi thông báo vào lúc đã chọn khi có thẻ đến hạn", fontSize = 11.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    Switch(
                        checked = state.remindersEnabled,
                        onCheckedChange = { enable ->
                            if (enable && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                                notifPermLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
                            } else {
                                vm.setRemindersEnabled(enable)
                            }
                        }
                    )
                }
                if (state.remindersEnabled) {
                    val timeLabel = String.format(Locale.US, "%02d:%02d", state.reminderHour, state.reminderMinute)
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text("Giờ nhắc ôn mỗi ngày", fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        OutlinedButton(
                            onClick = { showTimePickerDialog = true },
                            contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp),
                            shape = RoundedCornerShape(10.dp)
                        ) {
                            Text(timeLabel, fontWeight = FontWeight.Bold, fontSize = 13.5.sp)
                        }
                    }
                }
            }
        }

        // 3. Leech Words (tappable to jump into Dictionary + speak button)
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Từ hay quên", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    if (state.leechWords.isNotEmpty()) {
                        TextButton(onClick = onPracticeLeeches) {
                            Text("Ôn ngay", fontSize = 12.5.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }
                if (state.leechWords.isEmpty()) {
                    Text(
                        "Tuyệt vời! Bạn chưa bị vấp từ nào quá 3 lần.",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        fontSize = 13.sp
                    )
                } else {
                    state.leechWords.forEachIndexed { i, w ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { onOpenWordInDict(w.kanji) }
                                .padding(vertical = 4.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                                Text(
                                    "${w.kanji} (${w.hiragana})",
                                    fontWeight = FontWeight.SemiBold,
                                    fontSize = 14.sp,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                                Text(
                                    w.meaning,
                                    fontSize = 12.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                            Text(
                                "${w.lapses} lần",
                                color = MaterialTheme.colorScheme.secondary,
                                fontWeight = FontWeight.Bold,
                                fontSize = 12.sp,
                                maxLines = 1,
                                softWrap = false
                            )
                            IconButton(onClick = { vm.speak(w.hiragana.ifBlank { w.kanji }) }) {
                                Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = "Nghe", modifier = Modifier.size(18.dp))
                            }
                        }
                        if (i < state.leechWords.lastIndex) HorizontalDivider()
                    }
                }
            }
        }

        // 4. Backup & Restore (.kotojp)
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Sao lưu & Khôi phục", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                Text(
                    "Đồng bộ nhanh 2 chiều với KotoJP trên máy tính bằng mã QR qua Wi-Fi nội bộ (có mã hóa bảo vệ) hoặc sao lưu tệp riêng.",
                    fontSize = 12.5.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                Button(
                    onClick = { showQrScanner = true },
                    enabled = !state.lanSyncRunning,
                    modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                    shape = RoundedCornerShape(12.dp)
                ) {
                    Icon(painterResource(R.drawable.ic_ui_qr_code), contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(8.dp))
                    Text(if (state.lanSyncRunning) "Đang đồng bộ với PC..." else "Quét QR đồng bộ PC", fontWeight = FontWeight.Bold)
                }
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(
                        onClick = { exportBackupLauncher.launch("kotojp_backup.kotojp") },
                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_download), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(5.dp))
                        Text("Xuất sao lưu", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                    }
                    OutlinedButton(
                        onClick = { importBackupLauncher.launch(arrayOf("*/*")) },
                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                        contentPadding = PaddingValues(horizontal = 8.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_upload), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(5.dp))
                        Text("Khôi phục", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                    }
                }
                OutlinedButton(
                    onClick = {
                        val suffix = state.targetJlptLevel.lowercase(Locale.ROOT)
                        exportAnkiLauncher.launch("kotojp_anki_$suffix.tsv")
                    },
                    modifier = Modifier.fillMaxWidth().heightIn(min = 46.dp),
                    shape = RoundedCornerShape(12.dp)
                ) {
                    Icon(painterResource(R.drawable.ic_ui_download), contentDescription = null, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("Xuất thẻ sang Anki (.tsv)", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                }
                HorizontalDivider()
                Text("Đồng bộ 2 chiều qua thư mục Cloud (Drive / OneDrive / Máy)", fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                Text(
                    "Tự động gộp (LWW) giữa bản trên máy và bản trong thư mục — không bao giờ ghi đè làm mất dữ liệu thiết bị khác.",
                    fontSize = 11.5.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                OutlinedTextField(
                    value = passphraseDraft,
                    onValueChange = { passphraseDraft = it },
                    label = { Text("Mật khẩu mã hóa (tùy chọn, AES-256-GCM)") },
                    visualTransformation = PasswordVisualTransformation(),
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )
                if (state.cloudSyncEncrypted || passphraseDraft.isNotEmpty()) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.End
                    ) {
                        TextButton(
                            onClick = {
                                passphraseDraft = ""
                                vm.setCloudSyncPassphrase("")
                            }
                        ) {
                            Text("Xóa / Tắt mã hóa", fontSize = 12.sp)
                        }
                    }
                }
                if (state.autoBackupTreeUri.isBlank()) {
                    OutlinedButton(
                        onClick = { autoBackupFolderLauncher.launch(null) },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 46.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) {
                        Text("Chọn thư mục đồng bộ 2 chiều", fontSize = 12.5.sp)
                    }
                } else {
                    val folderName = remember(state.autoBackupTreeUri) {
                        AutoBackupManager.friendlyFolderName(state.autoBackupTreeUri)
                    }
                    val targetName = if (passphraseDraft.isNotBlank() || state.cloudSyncEncrypted) {
                        AutoBackupManager.AUTO_BACKUP_ENC_FILENAME
                    } else {
                        AutoBackupManager.AUTO_BACKUP_FILENAME
                    }
                    Text(
                        "Thư mục hiện tại: $folderName ($targetName)",
                        fontSize = 12.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    Button(
                        onClick = { vm.syncCloudBackupNow(passphraseDraft.takeIf { it.isNotBlank() }) },
                        enabled = !state.cloudSyncRunning,
                        modifier = Modifier.fillMaxWidth().heightIn(min = 46.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_sync), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(6.dp))
                        Text(if (state.cloudSyncRunning) "Đang đồng bộ..." else "Đồng bộ ngay")
                    }
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(
                            onClick = { autoBackupFolderLauncher.launch(null) },
                            modifier = Modifier.weight(1f),
                            shape = RoundedCornerShape(10.dp)
                        ) {
                            Text("Đổi thư mục", fontSize = 12.sp)
                        }
                        TextButton(
                            onClick = { vm.setAutoBackupTreeUri("") },
                            modifier = Modifier.weight(1f)
                        ) {
                            Text("Tắt đồng bộ", fontSize = 12.sp, color = MaterialTheme.colorScheme.error)
                        }
                    }
                }
                if (state.autoBackupStatus.isNotBlank()) {
                    Text(
                        state.autoBackupStatus,
                        fontSize = 12.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
                if (state.backupStatus.isNotBlank()) {
                    Text(
                        state.backupStatus,
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = if (state.backupIsError) MaterialTheme.colorScheme.error else kotoColors.goodColor
                    )
                }
            }
        }

        // 5. 1-Click Ed25519 Signed Auto-Update
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Cập nhật ứng dụng", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                    Surface(
                        shape = RoundedCornerShape(999.dp),
                        color = MaterialTheme.colorScheme.primaryContainer
                    ) {
                        Text(
                            text = "v${BuildConfig.VERSION_NAME}",
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onPrimaryContainer,
                            modifier = Modifier.padding(horizontal = 9.dp, vertical = 3.dp)
                        )
                    }
                }

                when (val upd = state.updateState) {
                    is UpdateUiState.Idle -> {
                        Button(
                            onClick = { vm.checkForUpdate() },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_sync), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Kiểm tra cập nhật")
                        }
                    }
                    is UpdateUiState.Checking -> {
                        Button(
                            onClick = {},
                            enabled = false,
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_sync), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Đang kiểm tra...")
                        }
                    }
                    is UpdateUiState.UpToDate -> {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                                Icon(
                                    painterResource(R.drawable.ic_ui_check),
                                    contentDescription = null,
                                    tint = kotoColors.goodColor,
                                    modifier = Modifier.size(16.dp)
                                )
                                Spacer(Modifier.width(6.dp))
                                Text(
                                    "Đang ở bản mới nhất (v${upd.currentVersion})",
                                    fontSize = 13.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = kotoColors.goodColor
                                )
                            }
                            TextButton(onClick = { vm.checkForUpdate() }) {
                                Text("Kiểm tra lại", fontSize = 12.5.sp)
                            }
                        }
                    }
                    is UpdateUiState.Available -> {
                        val rel = upd.update
                        val sizeMb = String.format(Locale.US, "%.1f MB", rel.sizeBytes.toDouble() / (1024.0 * 1024.0))
                        Text(
                            "Có bản mới v${rel.versionName} • $sizeMb",
                            fontSize = 13.5.sp,
                            fontWeight = FontWeight.Bold,
                            color = kotoColors.accentText
                        )
                        if (rel.releaseNotes.isNotBlank()) {
                            Text(
                                rel.releaseNotes,
                                fontSize = 12.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                maxLines = 4,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                        Button(
                            onClick = {
                                if (ApkInstaller.canInstallPackages(appContext)) {
                                    startApkDownloadAndInstall()
                                } else {
                                    pendingInstallResume = true
                                    showInstallPermDialog = true
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_download), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Cập nhật ngay")
                        }
                    }
                    is UpdateUiState.Downloading -> {
                        Text(upd.stageText, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        LinearProgressIndicator(progress = { upd.progress }, modifier = Modifier.fillMaxWidth())
                        Text(upd.progressText, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    is UpdateUiState.Verifying -> {
                        Text(upd.stageText, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                    }
                    is UpdateUiState.Error -> {
                        Text(upd.message, fontSize = 13.sp, color = MaterialTheme.colorScheme.error)
                        Button(
                            onClick = { vm.checkForUpdate() },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_sync), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Thử lại")
                        }
                    }
                }
            }
        }

        // 6. About, Licenses & Privacy + Diagnostics
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp)
        ) {
            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Giới thiệu, Giấy phép & Quyền riêng tư", fontWeight = FontWeight.Bold, fontSize = 16.sp)
                Text(
                    "KotoJP hoạt động offline 100%, không quảng cáo, không theo dõi hành vi người dùng.",
                    fontSize = 12.5.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(
                        onClick = { showAboutLegalSheet = true },
                        modifier = Modifier.weight(1f).heightIn(min = 46.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) {
                        Text("Xem giấy phép", fontSize = 12.5.sp, maxLines = 1)
                    }
                    OutlinedButton(
                        onClick = { exportDiagLauncher.launch("kotojp-diagnostics.log") },
                        modifier = Modifier.weight(1f).heightIn(min = 46.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) {
                        Text("Xuất nhật ký", fontSize = 12.5.sp, maxLines = 1)
                    }
                }
            }
        }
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

@Composable
private fun Forecast14DaysChart(days: List<DailyStat>) {
    val maxCount = (days.maxOfOrNull { it.count } ?: 1).coerceAtLeast(1)
    val total = days.sumOf { it.count }
    val kotoColors = LocalKotoColors.current
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth().height(90.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
            verticalAlignment = Alignment.Bottom
        ) {
            days.forEachIndexed { idx, d ->
                val h = if (d.count == 0) 4.dp else ((d.count.toFloat() / maxCount) * 68f).coerceAtLeast(8f).dp
                Column(
                    modifier = Modifier.weight(1f),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(3.dp)
                ) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(h)
                            .clip(RoundedCornerShape(4.dp))
                            .background(
                                when {
                                    d.count == 0 -> MaterialTheme.colorScheme.surfaceVariant
                                    idx == 0 -> MaterialTheme.colorScheme.secondary
                                    else -> MaterialTheme.colorScheme.primary
                                }
                            )
                    )
                    Text(
                        text = if (idx == 0) "Nay" else d.date.takeLast(2),
                        fontSize = 9.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1
                    )
                }
            }
        }
        Text(
            "Tổng $total thẻ dự kiến ôn trong ${days.size} ngày tới",
            fontSize = 12.sp,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        if (days.isNotEmpty() && days.first().count > 0) {
            Text(
                "Hôm nay đến hạn: ${days.first().count} thẻ",
                fontSize = 12.sp,
                fontWeight = FontWeight.SemiBold,
                color = kotoColors.accentText
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun MaturityBar(m: MaturityStats) {
    val total = (m.newCount + m.learningCount + m.youngCount + m.matureCount).coerceAtLeast(1).toFloat()
    val kotoColors = LocalKotoColors.current
    val items = listOf(
        Triple("Mới", m.newCount, kotoColors.borderStrong),
        Triple("Đang học", m.learningCount, kotoColors.hardColor),
        Triple("Đang ôn", m.youngCount, MaterialTheme.colorScheme.primary),
        Triple("Thành thạo", m.matureCount, kotoColors.goodColor)
    )
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(12.dp)
                .clip(RoundedCornerShape(999.dp))
                .background(MaterialTheme.colorScheme.surfaceVariant)
        ) {
            items.forEach { (_, count, col) ->
                if (count > 0) {
                    Box(
                        modifier = Modifier
                            .weight(count.toFloat() / total)
                            .height(12.dp)
                            .background(col)
                    )
                }
            }
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            items.forEach { (lbl, count, col) ->
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                    Box(modifier = Modifier.size(9.dp).clip(RoundedCornerShape(999.dp)).background(col))
                    Text("$lbl: $count", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
    }
}

@Composable
private fun LevelMasteryRow(lp: LevelProgressSummary) {
    val kotoColors = LocalKotoColors.current
    val totalItems = (lp.vocabTotal + lp.kanjiTotal + lp.grammarTotal + lp.readingTotal).coerceAtLeast(1)
    val doneItems = lp.vocabMastered + lp.kanjiMastered + lp.grammarMastered + lp.readingCompleted
    val pct = (doneItems.toFloat() / totalItems.toFloat()).coerceIn(0f, 1f)
    Column(verticalArrangement = Arrangement.spacedBy(5.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(lp.level, fontWeight = FontWeight.ExtraBold, fontSize = 14.sp, color = kotoColors.accentText)
            Text(
                text = if (lp.bestMockScore > 0) "Thi cao nhất: ${lp.bestMockScore}/100 · Đậu ${lp.mockExamPassedCount}x"
                else "${(pct * 100f).toInt()}% hoàn thành",
                fontSize = 11.5.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
        LinearProgressIndicator(
            progress = { pct },
            modifier = Modifier.fillMaxWidth().height(6.dp).clip(RoundedCornerShape(999.dp))
        )
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text("Từ ${lp.vocabMastered}/${lp.vocabTotal}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text("Kanji ${lp.kanjiMastered}/${lp.kanjiTotal}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text("NP ${lp.grammarMastered}/${lp.grammarTotal}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text("Đọc ${lp.readingCompleted}/${lp.readingTotal}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@Composable
private fun ExamHistoryRow(rec: ExamHistoryRecord) {
    val kotoColors = LocalKotoColors.current
    val dateStr = remember(rec.takenAt) {
        val ms = if (rec.takenAt in 1L..9_999_999_999L) rec.takenAt * 1000L else rec.takenAt
        if (ms <= 0L) "—" else SimpleDateFormat("dd/MM HH:mm", Locale.US).format(Date(ms))
    }
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 2.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(
                "${rec.jlptLevel} · ${if (rec.preset == "full") "Chuẩn 40 câu" else "Nhanh 20 câu"}",
                fontWeight = FontWeight.SemiBold,
                fontSize = 13.5.sp
            )
            Text(dateStr, fontSize = 11.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        Surface(
            shape = RoundedCornerShape(999.dp),
            color = if (rec.passed) kotoColors.goodBg else kotoColors.againBg
        ) {
            Text(
                "${rec.totalScore}/100 · ${if (rec.passed) "ĐẠT" else "CHƯA ĐẠT"}",
                fontSize = 11.sp,
                fontWeight = FontWeight.Bold,
                color = if (rec.passed) kotoColors.goodFg else kotoColors.againFg,
                modifier = Modifier.padding(horizontal = 9.dp, vertical = 3.dp)
            )
        }
    }
}
