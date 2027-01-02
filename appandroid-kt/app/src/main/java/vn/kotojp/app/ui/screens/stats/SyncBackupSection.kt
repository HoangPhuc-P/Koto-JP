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


@Composable
internal fun SyncBackupUpdateAndAboutCards(
    state: UiState,
    vm: KotoJpViewModel,
    passphraseDraft: String,
    onPassphraseChange: (String) -> Unit,
    onShowQrScanner: () -> Unit,
    onExportBackup: () -> Unit,
    onImportBackup: () -> Unit,
    onExportAnki: () -> Unit,
    onImportAnki: () -> Unit,
    onPickAutoBackupFolder: () -> Unit,
    onStartUpdate: () -> Unit,
    onShowAboutLegal: () -> Unit,
    onExportDiag: () -> Unit
) {
    val kotoColors = LocalKotoColors.current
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
                onClick = { onShowQrScanner() },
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
                    onClick = { onExportBackup() },
                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                    contentPadding = PaddingValues(horizontal = 8.dp),
                    shape = RoundedCornerShape(12.dp)
                ) {
                    Icon(painterResource(R.drawable.ic_ui_download), contentDescription = null, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(5.dp))
                    Text("Xuất sao lưu", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                }
                OutlinedButton(
                    onClick = { onImportBackup() },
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
                    onExportAnki()
                },
                modifier = Modifier.fillMaxWidth().heightIn(min = 46.dp),
                shape = RoundedCornerShape(12.dp)
            ) {
                Icon(painterResource(R.drawable.ic_ui_download), contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(6.dp))
                Text("Xuất thẻ sang Anki (.tsv)", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
            }
            OutlinedButton(
                onClick = onImportAnki,
                modifier = Modifier.fillMaxWidth().heightIn(min = 46.dp),
                shape = RoundedCornerShape(12.dp)
            ) {
                Icon(painterResource(R.drawable.ic_ui_upload), contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(6.dp))
                Text("Nhập thẻ Anki (.tsv)", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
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
                onValueChange = onPassphraseChange,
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
                            onPassphraseChange("")
                            vm.setCloudSyncPassphrase("")
                        }
                    ) {
                        Text("Xóa / Tắt mã hóa", fontSize = 12.sp)
                    }
                }
            }
            if (state.autoBackupTreeUri.isBlank()) {
                OutlinedButton(
                    onClick = { onPickAutoBackupFolder() },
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
                        onClick = { onPickAutoBackupFolder() },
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
                            onStartUpdate()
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
                    LinearProgressIndicator(
                        progress = { upd.progress },
                        modifier = Modifier.fillMaxWidth(),
                        color = kotoColors.accentText,
                        trackColor = MaterialTheme.colorScheme.surfaceVariant
                    )
                    Text(upd.progressText, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                is UpdateUiState.Verifying -> {
                    Text(upd.stageText, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                    LinearProgressIndicator(
                        modifier = Modifier.fillMaxWidth(),
                        color = kotoColors.accentText,
                        trackColor = MaterialTheme.colorScheme.surfaceVariant
                    )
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
                    onClick = { onShowAboutLegal() },
                    modifier = Modifier.weight(1f).heightIn(min = 46.dp),
                    shape = RoundedCornerShape(12.dp)
                ) {
                    Text("Xem giấy phép", fontSize = 12.5.sp, maxLines = 1)
                }
                OutlinedButton(
                    onClick = { onExportDiag() },
                    modifier = Modifier.weight(1f).heightIn(min = 46.dp),
                    shape = RoundedCornerShape(12.dp)
                ) {
                    Text("Xuất nhật ký", fontSize = 12.5.sp, maxLines = 1)
                }
            }
        }
    }
}
