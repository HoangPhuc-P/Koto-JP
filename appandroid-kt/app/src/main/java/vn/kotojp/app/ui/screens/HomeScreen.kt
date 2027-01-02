package vn.kotojp.app.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import kotlinx.coroutines.CancellationException
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch
import uniffi.kotojp_core.ExamQuestion
import uniffi.kotojp_core.PlacementResult
import vn.kotojp.app.R
import vn.kotojp.app.state.UiState
import vn.kotojp.app.ui.theme.IndigoButtonDark
import vn.kotojp.app.ui.theme.IndigoDeep
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder
import java.util.Locale

private val GOAL_PRESETS = listOf(10 to "10 thẻ", 20 to "20 (Khuyên)", 30 to "30 thẻ")

internal val TARGET_LEVEL_OPTIONS = listOf(
    "BEGINNER" to "Chưa biết chữ",
    "N5" to "N5",
    "N4" to "N4",
    "N3" to "N3",
    "N2" to "N2",
    "N1" to "N1",
    "ALL" to "Tất cả"
)

internal data class HomeHeroCopy(
    val title: String,
    val subtitle: String,
    val ctaLabel: String
)

internal fun resolveHomeHeroCopy(dueCount: Int, reviewedToday: Int, dailyGoal: Int): HomeHeroCopy {
    val safeGoal = dailyGoal.coerceAtLeast(1)
    return when {
        dueCount == 0 && reviewedToday == 0 -> HomeHeroCopy(
            title = "Sẵn sàng bắt đầu buổi học hôm nay!",
            subtitle = "Bắt đầu với vài thẻ đầu tiên để xây dựng thói quen mỗi ngày.",
            ctaLabel = "Bắt đầu học"
        )
        dueCount == 0 && reviewedToday >= safeGoal -> HomeHeroCopy(
            title = "Hoàn thành mục tiêu hôm nay!",
            subtitle = "Bạn có thể học thêm từ mới hoặc ôn lại các bài đã học.",
            ctaLabel = "Học thêm"
        )
        dueCount == 0 -> HomeHeroCopy(
            title = "Đã ôn hết thẻ đến hạn!",
            subtitle = "Bạn đã xong thẻ đến hạn. Học thêm để đạt mục tiêu hôm nay nhé.",
            ctaLabel = "Học thêm"
        )
        reviewedToday >= safeGoal -> HomeHeroCopy(
            title = "Hoàn thành mục tiêu hôm nay!",
            subtitle = "Bạn còn $dueCount thẻ đến giờ ôn nếu muốn học thêm.",
            ctaLabel = "Ôn tiếp"
        )
        else -> HomeHeroCopy(
            title = "Còn $dueCount thẻ đến giờ ôn",
            subtitle = "Ôn lại đúng lúc sắp quên giúp bạn nhớ từ vựng lâu và tự nhiên hơn.",
            ctaLabel = "Ôn ngay"
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun HomeScreen(
    state: UiState,
    onSetDailyGoal: (Int) -> Unit,
    onStartQuickReview: () -> Unit,
    onPracticeLeeches: () -> Unit,
    onStudyLesson: (Int) -> Unit,
    modifier: Modifier = Modifier,
    onSetTargetLevel: (String) -> Unit = {},
    onOpenKanaChart: () -> Unit = {},
    onOpenKanjiTab: () -> Unit = {},
    onOpenGrammarTab: () -> Unit = {},
    onOpenReadingTab: () -> Unit = {},
    onGeneratePlacementTest: suspend () -> List<ExamQuestion> = { emptyList() },
    onEvaluatePlacementTest: suspend (List<ExamQuestion>, List<Int>) -> PlacementResult? = { _, _ -> null },
    onApplyPlacementLevel: (String) -> Unit = onSetTargetLevel
) {
    val stats = state.stats ?: return
    var showPlacementSheet by remember { mutableStateOf(false) }
    val dailyGoal = state.dailyGoal.coerceAtLeast(1)
    val goalProgress = (stats.reviewedToday.toFloat() / dailyGoal).coerceIn(0f, 1f)
    val kotoColors = LocalKotoColors.current
    val heroCopy = remember(stats.dueCount, stats.reviewedToday, dailyGoal) {
        resolveHomeHeroCopy(stats.dueCount, stats.reviewedToday, dailyGoal)
    }

    val suggestedLessons = remember(state.lessons, state.targetJlptLevel) {
        val scoped = when (state.targetJlptLevel) {
            "N5", "N4", "N3", "N2", "N1" -> state.lessons.filter { it.level == state.targetJlptLevel }
            "BEGINNER" -> state.lessons.filter { it.level == "N5" }
            else -> state.lessons
        }
        val pool = scoped.ifEmpty { state.lessons }
        pool.sortedWith(
            compareByDescending<uniffi.kotojp_core.LessonSummary> { it.due }
                .thenByDescending { it.mastered < it.total }
                .thenByDescending { it.mastered }
                .thenBy { it.lesson }
        ).take(3)
    }

    Column(
        modifier = modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        if (!state.onboardingDone) {
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
                shape = RoundedCornerShape(16.dp)
            ) {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            "Chào mừng bạn đến với KotoJP!",
                            fontWeight = FontWeight.Bold,
                            fontSize = 15.sp,
                            color = MaterialTheme.colorScheme.onPrimaryContainer
                        )
                        TextButton(onClick = { onSetDailyGoal(state.dailyGoal) }) {
                            Text("Để sau", fontSize = 12.sp)
                        }
                    }
                    Text(
                        "Trình độ hiện tại của bạn:",
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onPrimaryContainer
                    )
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        TARGET_LEVEL_OPTIONS.forEach { (code, label) ->
                            FilterChip(
                                selected = state.targetJlptLevel == code,
                                onClick = { onSetTargetLevel(code) },
                                label = { Text(label, fontSize = 11.5.sp, maxLines = 1, softWrap = false) }
                            )
                        }
                    }
                    Text(
                        "Chọn nhịp học mỗi ngày (có thể đổi lại trong Thống kê):",
                        fontSize = 12.5.sp,
                        color = MaterialTheme.colorScheme.onPrimaryContainer
                    )
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        GOAL_PRESETS.forEach { (g, lbl) ->
                            val isRec = g == 20
                            val iconRes = when (g) {
                                10 -> R.drawable.ic_ui_target
                                20 -> R.drawable.ic_ui_flame
                                else -> R.drawable.ic_ui_sparkles
                            }
                            if (isRec) {
                                Button(
                                    onClick = { onSetDailyGoal(g) },
                                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                                    contentPadding = PaddingValues(horizontal = 4.dp),
                                    shape = RoundedCornerShape(10.dp)
                                ) {
                                    Icon(painterResource(iconRes), contentDescription = null, modifier = Modifier.size(13.dp))
                                    Spacer(Modifier.width(3.dp))
                                    Text(lbl, fontSize = 11.sp, maxLines = 1, softWrap = false)
                                }
                            } else {
                                OutlinedButton(
                                    onClick = { onSetDailyGoal(g) },
                                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                                    contentPadding = PaddingValues(horizontal = 4.dp),
                                    shape = RoundedCornerShape(10.dp)
                                ) {
                                    Icon(painterResource(iconRes), contentDescription = null, modifier = Modifier.size(13.dp))
                                    Spacer(Modifier.width(3.dp))
                                    Text(lbl, fontSize = 11.sp, maxLines = 1, softWrap = false)
                                }
                            }
                        }
                    }
                }
            }
        }

        if (state.targetJlptLevel == "BEGINNER") {
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.secondaryContainer),
                shape = RoundedCornerShape(16.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier.padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            "Bắt đầu từ bảng chữ cái?",
                            fontWeight = FontWeight.Bold,
                            fontSize = 14.sp,
                            color = MaterialTheme.colorScheme.onSecondaryContainer
                        )
                        Text(
                            "Học Hiragana & Katakana kèm phát âm và mẹo nhớ tiếng Việt.",
                            fontSize = 12.sp,
                            color = MaterialTheme.colorScheme.onSecondaryContainer
                        )
                    }
                    Button(
                        onClick = onOpenKanaChart,
                        modifier = Modifier.heightIn(min = 44.dp),
                        contentPadding = PaddingValues(horizontal = 12.dp),
                        shape = RoundedCornerShape(10.dp)
                    ) {
                        Text("Học Kana", fontSize = 12.5.sp, fontWeight = FontWeight.Bold, maxLines = 1)
                    }
                }
            }
        }

        // Single Zen-Clean Hero Card with 1 primary CTA
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(22.dp))
                .background(Brush.linearGradient(listOf(IndigoDeep, IndigoButtonDark)))
                .padding(20.dp)
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(
                    text = heroCopy.title,
                    color = Color.White,
                    fontSize = 21.sp,
                    fontWeight = FontWeight.ExtraBold,
                    lineHeight = 27.sp
                )
                Text(
                    text = heroCopy.subtitle,
                    color = Color(0xFFEEF2FF),
                    fontSize = 13.sp
                )
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween
                    ) {
                        Text("Mục tiêu hôm nay", color = Color.White, fontSize = 12.sp)
                        Text(
                            "${stats.reviewedToday}/$dailyGoal thẻ",
                            color = Color.White,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold
                        )
                    }
                    LinearProgressIndicator(
                        progress = { goalProgress },
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(7.dp)
                            .clip(RoundedCornerShape(999.dp)),
                        color = Color.White,
                        trackColor = Color.White.copy(alpha = 0.28f)
                    )
                }

                Button(
                    onClick = onStartQuickReview,
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = 48.dp),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = Color.White,
                        contentColor = IndigoDeep
                    ),
                    shape = RoundedCornerShape(12.dp)
                ) {
                    Icon(
                        painterResource(R.drawable.ic_ui_play),
                        contentDescription = null,
                        modifier = Modifier.size(18.dp)
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(
                        heroCopy.ctaLabel,
                        fontWeight = FontWeight.Bold,
                        fontSize = 15.sp,
                        maxLines = 1,
                        softWrap = false
                    )
                }
            }
        }

        // 3 Clean KPI Cards + Streak Freeze shield badge
        val freezes = state.dailyPlan?.streakFreezes ?: 0
        val freezeNote = when {
            state.dailyPlan?.freezeUsedRecently == true -> "Đã dùng khiên bảo vệ"
            freezes > 0 -> "Khiên bảo vệ: $freezes/3"
            else -> "Hôm nay: ${stats.reviewedToday}"
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(IntrinsicSize.Max),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            StatMiniCard(
                title = if (freezes > 0) "Chuỗi học 🛡$freezes" else "Chuỗi học",
                value = "${state.dailyPlan?.streakDays ?: stats.streakDays} ngày",
                sub = freezeNote,
                modifier = Modifier.weight(1f).fillMaxHeight()
            )
            StatMiniCard(
                title = "Đã thuộc",
                value = "${stats.masteredCount}/${stats.totalVocab}",
                sub = "${stats.newCount} từ mới",
                modifier = Modifier.weight(1f).fillMaxHeight()
            )
            StatMiniCard(
                title = "Tỉ lệ nhớ",
                value = if (stats.retentionRate > 0.0) String.format(Locale.US, "%.0f%%", stats.retentionRate) else "—",
                sub = if (stats.retentionRate > 0.0) "Dựa trên lượt ôn" else "Chưa ôn",
                modifier = Modifier.weight(1f).fillMaxHeight()
            )
        }

        // Level-scoped target progress card + quick N5-N1 switcher
        val quickLevels = listOf("N5", "N4", "N3", "N2", "N1")
        val lp = state.levelProgress
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(16.dp),
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        text = if (lp != null) "Mục tiêu ${lp.level}: ${lp.vocabMastered} / ${lp.vocabTotal} từ"
                        else "Chuyển nhanh cấp độ JLPT",
                        fontWeight = FontWeight.Bold,
                        fontSize = 14.5.sp,
                        color = kotoColors.accentText
                    )
                    if (lp != null && lp.vocabTotal > 0) {
                        val pct = ((lp.vocabMastered.toFloat() / lp.vocabTotal.toFloat()) * 100f).toInt()
                        Text("$pct%", fontSize = 12.5.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                    }
                }
                if (lp != null) {
                    val vPct = if (lp.vocabTotal > 0) lp.vocabMastered.toFloat() / lp.vocabTotal.toFloat() else 0f
                    LinearProgressIndicator(
                        progress = { vPct.coerceIn(0f, 1f) },
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(6.dp)
                            .clip(RoundedCornerShape(999.dp)),
                        color = kotoColors.accentText,
                        trackColor = MaterialTheme.colorScheme.surfaceVariant
                    )
                    FlowRow(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalArrangement = Arrangement.spacedBy(2.dp)
                    ) {
                        Text(
                            "Kanji ${lp.kanjiMastered}/${lp.kanjiTotal}",
                            fontSize = 11.5.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                        Text(
                            "Ngữ pháp ${lp.grammarMastered}/${lp.grammarTotal}",
                            fontSize = 11.5.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                        Text(
                            "Đọc ${lp.readingCompleted}/${lp.readingTotal}",
                            fontSize = 11.5.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    quickLevels.forEach { lvl ->
                        val active = state.targetJlptLevel == lvl ||
                            (state.targetJlptLevel !in quickLevels && lvl == (lp?.level ?: "N5"))
                        Surface(
                            onClick = { onSetTargetLevel(lvl) },
                            shape = RoundedCornerShape(999.dp),
                            color = if (active) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surface,
                            border = BorderStroke(
                                1.dp,
                                if (active) MaterialTheme.colorScheme.primary else kotoColors.borderStrong
                            ),
                            modifier = Modifier.weight(1f).heightIn(min = 36.dp)
                        ) {
                            Box(contentAlignment = Alignment.Center, modifier = Modifier.padding(horizontal = 4.dp, vertical = 6.dp)) {
                                Text(
                                    lvl,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Bold,
                                    color = if (active) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
                                    maxLines = 1,
                                    softWrap = false
                                )
                            }
                        }
                    }
                }
            }
        }

        // Level-scoped Daily Checklist (Kana step shown only for BEGINNER)
        state.dailyPlan?.let { plan ->
            val vocabDone = plan.reviewedToday >= plan.dailyGoal.coerceAtLeast(1)
            val kanjiDone = plan.kanjiReviewedToday > 0 || plan.kanjiDue == 0
            val grammarDone = plan.grammarReviewedToday > 0 || plan.grammarDue == 0
            val readingDone = plan.readingDoneToday > 0
            val isBeginner = state.targetJlptLevel == "BEGINNER"
            val scopeLabel = state.targetJlptLevel.takeIf { it in quickLevels } ?: ""
            val activeLp = state.allLevelProgress.firstOrNull { it.level.equals(state.targetJlptLevel, ignoreCase = true) }
            val kanjiNew = activeLp?.let { (it.kanjiTotal - it.kanjiMastered).coerceAtLeast(0) } ?: 0
            val grammarNew = activeLp?.let { (it.grammarTotal - it.grammarMastered).coerceAtLeast(0) } ?: 0
            val kanjiLabel = if (plan.kanjiDue == 0 && kanjiNew > 0) {
                "Kanji SRS (0 đến hạn · $kanjiNew mới)"
            } else {
                "Kanji SRS (đã ôn: ${plan.kanjiReviewedToday} · đến hạn: ${plan.kanjiDue})"
            }
            val grammarLabel = if (plan.grammarDue == 0 && grammarNew > 0) {
                "Ngữ pháp SRS (0 đến hạn · $grammarNew mới)"
            } else {
                "Ngữ pháp SRS (đến hạn: ${plan.grammarDue})"
            }
            val steps = buildList {
                if (isBeginner) add(Triple("Bảng chữ cái Kana (Hiragana & Katakana)", false, onOpenKanaChart))
                add(Triple("Từ vựng SRS (${plan.reviewedToday}/${plan.dailyGoal})", vocabDone, onStartQuickReview))
                add(Triple(kanjiLabel, kanjiDone, onOpenKanjiTab))
                add(Triple(grammarLabel, grammarDone, onOpenGrammarTab))
                add(Triple("Đọc hiểu Dokkai (hôm nay: ${plan.readingDoneToday})", readingDone, onOpenReadingTab))
            }
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(16.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            if (scopeLabel.isNotEmpty()) "Lộ trình hôm nay · $scopeLabel" else "Lộ trình hôm nay",
                            fontWeight = FontWeight.Bold,
                            fontSize = 14.5.sp
                        )
                        val stepsDone = steps.count { it.second }
                        Text("$stepsDone/${steps.size}", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                    }
                    steps.forEachIndexed { idx, (label, done, action) ->
                        ChecklistRow("${idx + 1}. $label", done, action)
                    }
                }
            }
        }

        OutlinedButton(
            onClick = { showPlacementSheet = true },
            modifier = Modifier.fillMaxWidth().heightIn(min = 46.dp),
            shape = RoundedCornerShape(12.dp)
        ) {
            Icon(painterResource(R.drawable.ic_ui_target), contentDescription = null, modifier = Modifier.size(16.dp))
            Spacer(Modifier.width(6.dp))
            Text("Kiểm tra trình độ (2 phút)", fontWeight = FontWeight.SemiBold, fontSize = 13.sp)
        }

        // Compact Leech Nudge Banner (only shown when leechCount > 0)
        if (stats.leechCount > 0) {
            Surface(
                shape = RoundedCornerShape(14.dp),
                color = MaterialTheme.colorScheme.secondaryContainer,
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        modifier = Modifier.weight(1f).padding(end = 8.dp)
                    ) {
                        Icon(
                            painterResource(R.drawable.ic_ui_sparkles),
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.onSecondaryContainer,
                            modifier = Modifier.size(16.dp)
                        )
                        Text(
                            "Bạn có ${stats.leechCount} từ hay quên — ôn lại ngay!",
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = MaterialTheme.colorScheme.onSecondaryContainer
                        )
                    }
                    TextButton(
                        onClick = onPracticeLeeches,
                        modifier = Modifier.heightIn(min = 48.dp)
                    ) {
                        Text(
                            "Ôn ngay",
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onSecondaryContainer
                        )
                    }
                }
            }
        }

        // 3 Smart Suggested Lessons
        if (suggestedLessons.isNotEmpty()) {
            Text(
                "Bài học đề xuất",
                fontWeight = FontWeight.Bold,
                fontSize = 15.5.sp,
                color = MaterialTheme.colorScheme.onBackground
            )
            suggestedLessons.forEach { l ->
                val pct = if (l.total > 0) l.mastered.toFloat() / l.total.toFloat() else 0f
                Card(
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                    border = kotoCardBorder(),
                    shape = RoundedCornerShape(16.dp),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Row(
                        modifier = Modifier.padding(14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(
                                "Bài ${l.lesson} · ${l.mastered}/${l.total} thuộc",
                                fontSize = 11.5.sp,
                                fontWeight = FontWeight.Bold,
                                color = kotoColors.accentText
                            )
                            Text(
                                l.title,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 14.sp,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            LinearProgressIndicator(
                                progress = { pct },
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(5.dp)
                                    .clip(RoundedCornerShape(999.dp)),
                                color = kotoColors.accentText,
                                trackColor = MaterialTheme.colorScheme.surfaceVariant
                            )
                        }
                        OutlinedButton(
                            onClick = { onStudyLesson(l.lesson) },
                            modifier = Modifier.heightIn(min = 48.dp),
                            contentPadding = PaddingValues(horizontal = 12.dp),
                            shape = RoundedCornerShape(10.dp)
                        ) {
                            Text(
                                if (l.due > 0) "Ôn ${l.due}" else "Ôn lại",
                                fontSize = 12.5.sp,
                                maxLines = 1,
                                softWrap = false
                            )
                        }
                    }
                }
            }
        }
        Spacer(Modifier.height(4.dp))
    }

    if (showPlacementSheet) {
        PlacementTestSheet(
            onGenerate = onGeneratePlacementTest,
            onEvaluate = onEvaluatePlacementTest,
            onApplyLevel = { level ->
                onApplyPlacementLevel(level)
                showPlacementSheet = false
            },
            onDismiss = { showPlacementSheet = false }
        )
    }
}

@Composable
private fun ChecklistRow(label: String, done: Boolean, onClick: () -> Unit) {
    val kotoColors = LocalKotoColors.current
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.weight(1f)
        ) {
            Icon(
                painterResource(if (done) R.drawable.ic_ui_check else R.drawable.ic_ui_chevron_right),
                contentDescription = null,
                tint = if (done) kotoColors.goodColor else MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(16.dp)
            )
            Text(
                label,
                fontSize = 13.sp,
                fontWeight = if (done) FontWeight.SemiBold else FontWeight.Normal,
                color = if (done) kotoColors.goodColor else MaterialTheme.colorScheme.onSurface
            )
        }
        TextButton(onClick = onClick) {
            Text(if (done) "Xem" else "Làm ngay", fontSize = 12.sp)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun PlacementTestSheet(
    onGenerate: suspend () -> List<ExamQuestion>,
    onEvaluate: suspend (List<ExamQuestion>, List<Int>) -> PlacementResult?,
    onApplyLevel: (String) -> Unit,
    onDismiss: () -> Unit
) {
    var loading by remember { mutableStateOf(true) }
    var questions by remember { mutableStateOf<List<ExamQuestion>>(emptyList()) }
    var answers by remember { mutableStateOf<List<Int>>(emptyList()) }
    var idx by remember { mutableIntStateOf(0) }
    var result by remember { mutableStateOf<PlacementResult?>(null) }
    var evaluating by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val kotoColors = LocalKotoColors.current

    LaunchedEffect(Unit) {
        loading = true
        try {
            val qs = onGenerate()
            questions = qs
            answers = List(qs.size) { -1 }
        } catch (e: CancellationException) {
            throw e
        } catch (_: Exception) {
            questions = emptyList()
        } finally {
            loading = false
        }
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Text("Kiểm tra trình độ nhanh (10 câu)", fontWeight = FontWeight.ExtraBold, fontSize = 18.sp)
            when {
                loading -> Box(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 32.dp),
                    contentAlignment = Alignment.Center
                ) { CircularProgressIndicator() }

                result != null -> {
                    val res = result
                    if (res != null) {
                        Text(
                            "Trình độ gợi ý: ${res.recommendedLevel}",
                            fontSize = 20.sp,
                            fontWeight = FontWeight.ExtraBold,
                            color = kotoColors.accentText
                        )
                        Text(
                            "Điểm: ${res.score}/${res.total} · Nên bắt đầu từ Bài ${res.firstLessonHint}",
                            fontSize = 13.5.sp,
                            fontWeight = FontWeight.SemiBold
                        )
                        Text(res.summaryVi, fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = onDismiss, modifier = Modifier.weight(1f)) { Text("Đóng") }
                            Button(
                                onClick = { onApplyLevel(res.recommendedLevel) },
                                modifier = Modifier.weight(1f)
                            ) { Text("Áp dụng ${res.recommendedLevel}") }
                        }
                    }
                }

                questions.isEmpty() -> {
                    Text("Chưa thể tạo bài kiểm tra trình độ.", textAlign = TextAlign.Center)
                    Button(onClick = onDismiss, modifier = Modifier.fillMaxWidth()) { Text("Đóng") }
                }

                else -> {
                    val q = questions[idx]
                    val chosen = answers.getOrElse(idx) { -1 }
                    LinearProgressIndicator(
                        progress = { (idx + 1).toFloat() / questions.size.coerceAtLeast(1).toFloat() },
                        modifier = Modifier.fillMaxWidth().height(6.dp).clip(RoundedCornerShape(999.dp)),
                        color = LocalKotoColors.current.accentText,
                        trackColor = MaterialTheme.colorScheme.surfaceVariant
                    )
                    Text("Câu ${idx + 1}/${questions.size}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Text(q.prompt, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                    q.options.forEachIndexed { oIdx, opt ->
                        OutlinedButton(
                            onClick = {
                                answers = answers.toMutableList().apply {
                                    if (idx in indices) this[idx] = oIdx
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp),
                            colors = ButtonDefaults.outlinedButtonColors(
                                containerColor = if (chosen == oIdx) MaterialTheme.colorScheme.primaryContainer else Color.Transparent
                            )
                        ) {
                            Text(opt, modifier = Modifier.fillMaxWidth(), textAlign = TextAlign.Start)
                        }
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(
                            onClick = { if (idx > 0) idx -= 1 },
                            enabled = idx > 0,
                            modifier = Modifier.weight(1f)
                        ) { Text("Trước") }
                        Button(
                            onClick = {
                                if (idx + 1 < questions.size) {
                                    idx += 1
                                } else if (!evaluating) {
                                    evaluating = true
                                    scope.launch {
                                        try {
                                            result = onEvaluate(questions, answers)
                                        } finally {
                                            evaluating = false
                                        }
                                    }
                                }
                            },
                            enabled = !evaluating,
                            modifier = Modifier.weight(1f)
                        ) {
                            Text(if (idx + 1 < questions.size) "Tiếp" else "Xem kết quả")
                        }
                    }
                }
            }
            Spacer(Modifier.height(12.dp))
        }
    }
}

@Composable
private fun StatMiniCard(
    modifier: Modifier = Modifier,
    title: String,
    value: String,
    sub: String
) {
    val kotoColors = LocalKotoColors.current
    Card(
        modifier = modifier,
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        border = kotoCardBorder(),
        shape = RoundedCornerShape(16.dp)
    ) {
        Column(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Text(
                title,
                fontSize = 11.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Text(
                value,
                fontSize = 18.sp,
                fontWeight = FontWeight.ExtraBold,
                color = kotoColors.accentText,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Text(
                sub,
                fontSize = 10.5.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}
