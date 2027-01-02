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


internal val STATS_GOAL_OPTIONS = listOf(10, 20, 30)

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun SettingsCard(
    state: UiState,
    vm: KotoJpViewModel,
    onShowTimePicker: () -> Unit,
    onRequestNotifPermission: () -> Unit
) {
    val kotoColors = LocalKotoColors.current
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
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Hiển thị phiên âm chữ cái (Romaji)", fontWeight = FontWeight.Medium, fontSize = 14.sp, modifier = Modifier.weight(1f))
                    Switch(checked = state.showRomaji, onCheckedChange = { vm.toggleShowRomaji() })
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Tự phát âm khi lật thẻ", fontWeight = FontWeight.Medium, fontSize = 14.sp, modifier = Modifier.weight(1f))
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
                            onRequestNotifPermission()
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
                        onClick = { onShowTimePicker() },
                        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp),
                        shape = RoundedCornerShape(10.dp)
                    ) {
                        Text(timeLabel, fontWeight = FontWeight.Bold, fontSize = 13.5.sp)
                    }
                }
            }
        }
    }
}

@Composable
internal fun LeechWordsCard(
    state: UiState,
    vm: KotoJpViewModel,
    onPracticeLeeches: () -> Unit,
    onOpenWordInDict: (String) -> Unit
) {
    val kotoColors = LocalKotoColors.current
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
                            color = kotoColors.accentSecondary,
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
}
