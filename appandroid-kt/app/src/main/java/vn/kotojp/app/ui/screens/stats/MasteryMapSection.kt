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
internal fun OverviewAndMasteryCards(state: UiState) {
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

}

@Composable
internal fun Forecast14DaysChart(days: List<DailyStat>) {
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
                                    idx == 0 -> kotoColors.accentSecondary
                                    else -> kotoColors.accentText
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
internal fun MaturityBar(m: MaturityStats) {
    val total = (m.newCount + m.learningCount + m.youngCount + m.matureCount).coerceAtLeast(1).toFloat()
    val kotoColors = LocalKotoColors.current
    val items = listOf(
        Triple("Mới", m.newCount, kotoColors.borderStrong),
        Triple("Đang học", m.learningCount, kotoColors.hardColor),
        Triple("Đang ôn", m.youngCount, kotoColors.accentText),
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

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun LevelMasteryRow(lp: LevelProgressSummary) {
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
            modifier = Modifier.fillMaxWidth().height(6.dp).clip(RoundedCornerShape(999.dp)),
            color = kotoColors.accentText,
            trackColor = MaterialTheme.colorScheme.surfaceVariant
        )
        FlowRow(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Text("Từ ${lp.vocabMastered}/${lp.vocabTotal}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text("Kanji ${lp.kanjiMastered}/${lp.kanjiTotal}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text("NP ${lp.grammarMastered}/${lp.grammarTotal}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text("Đọc ${lp.readingCompleted}/${lp.readingTotal}", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@Composable
internal fun ExamHistoryRow(rec: ExamHistoryRecord) {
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
