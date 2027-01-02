package vn.kotojp.app.ui.screens.courses

import android.os.SystemClock
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.kotojp_core.KanjiCardEntry
import uniffi.kotojp_core.LevelProgressSummary
import uniffi.kotojp_core.ReviewRating
import vn.kotojp.app.R
import vn.kotojp.app.ui.components.KanjiStrokeDiagram
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun KanjiCourseTab(
    entries: List<KanjiCardEntry>,
    selectedLevel: String,
    allLevelProgress: List<LevelProgressSummary>,
    onSelectLevel: (String) -> Unit,
    onSubmitReview: (kanjiChar: String, rating: ReviewRating, strokeScore: Int, durationMs: Long) -> Unit,
    onOpenWordInDict: (String) -> Unit,
    onSpeak: (String) -> Unit
) {
    val kotoColors = LocalKotoColors.current
    var selectedKanji by remember(selectedLevel) { mutableStateOf<KanjiCardEntry?>(null) }
    val levelSummary = remember(allLevelProgress, selectedLevel) {
        allLevelProgress.find { it.level == selectedLevel }
    }
    val masteredCount = levelSummary?.kanjiMastered ?: entries.count { it.isMastered }
    val totalCount = (levelSummary?.kanjiTotal ?: entries.size).coerceAtLeast(entries.size)
    val dueCount = levelSummary?.kanjiDue ?: entries.count { !it.isMastered }
    val pct = if (totalCount > 0) masteredCount.toFloat() / totalCount.toFloat() else 0f

    Column(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            KANJI_LEVELS.forEach { lvl ->
                FilterChip(
                    selected = selectedLevel == lvl,
                    onClick = { onSelectLevel(lvl) },
                    label = { Text(lvl, fontWeight = FontWeight.Bold, maxLines = 1, softWrap = false) }
                )
            }
        }

        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(14.dp),
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        "Kanji $selectedLevel: $masteredCount/$totalCount đã thuộc",
                        fontSize = 13.sp,
                        fontWeight = FontWeight.Bold,
                        color = kotoColors.accentText
                    )
                    Text(
                        "Cần ôn: $dueCount",
                        fontSize = 12.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
                LinearProgressIndicator(
                    progress = { pct },
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(6.dp)
                        .clip(RoundedCornerShape(999.dp)),
                    color = kotoColors.accentText,
                    trackColor = MaterialTheme.colorScheme.surfaceVariant
                )
            }
        }

        if (entries.isEmpty()) {
            Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text(
                    "Chưa có dữ liệu Kanji cho cấp độ $selectedLevel.",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    fontSize = 14.sp
                )
            }
        } else {
            LazyVerticalGrid(
                columns = GridCells.Adaptive(minSize = 72.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                contentPadding = PaddingValues(bottom = 14.dp),
                modifier = Modifier.fillMaxSize()
            ) {
                items(
                    items = entries,
                    key = { it.info.character },
                    contentType = { "kanji_cell" }
                ) { item ->
                    val border = when {
                        item.isMastered -> BorderStroke(1.5.dp, kotoColors.goodColor)
                        item.reps > 0 -> BorderStroke(1.dp, LocalKotoColors.current.accentText)
                        else -> kotoCardBorder()
                    }
                    Card(
                        colors = CardDefaults.cardColors(
                            containerColor = if (item.isMastered) kotoColors.goodBg.copy(alpha = 0.35f)
                            else MaterialTheme.colorScheme.surface
                        ),
                        border = border,
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier.clickable { selectedKanji = item }
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(vertical = 8.dp, horizontal = 4.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(2.dp)
                        ) {
                            Text(
                                text = item.info.character,
                                fontSize = 26.sp,
                                fontWeight = FontWeight.Bold,
                                color = MaterialTheme.colorScheme.onSurface
                            )
                            Text(
                                text = item.info.hanviet.ifBlank { "${item.info.strokeCount} nét" },
                                fontSize = 10.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = if (item.isMastered) kotoColors.goodColor else kotoColors.accentText,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                            if (item.bestStrokeScore > 0) {
                                Text(
                                    text = "${item.bestStrokeScore}đ",
                                    fontSize = 9.5.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                        }
                    }
                }
            }
        }
    }

    selectedKanji?.let { entry ->
        KanjiPracticeSheet(
            entry = entry,
            onSubmitReview = { rating, score, dur ->
                onSubmitReview(entry.info.character, rating, score, dur)
                selectedKanji = null
            },
            onOpenWordInDict = {
                val ch = entry.info.character
                selectedKanji = null
                onOpenWordInDict(ch)
            },
            onSpeak = onSpeak,
            onDismiss = { selectedKanji = null }
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun KanjiPracticeSheet(
    entry: KanjiCardEntry,
    onSubmitReview: (ReviewRating, Int, Long) -> Unit,
    onOpenWordInDict: () -> Unit,
    onSpeak: (String) -> Unit,
    onDismiss: () -> Unit
) {
    val kotoColors = LocalKotoColors.current
    val info = entry.info
    val openedAtMs = remember(info.character) { SystemClock.elapsedRealtime() }
    var lastStrokeScore by remember(info.character) { mutableIntStateOf(entry.bestStrokeScore) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier.weight(1f)
                ) {
                    Text(info.character, fontSize = 44.sp, fontWeight = FontWeight.ExtraBold)
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            listOf(info.hanviet, info.jlpt).filter { it.isNotBlank() }.joinToString(" · "),
                            fontSize = 14.sp,
                            fontWeight = FontWeight.Bold,
                            color = kotoColors.accentText
                        )
                        Text(
                            info.meaningVi.ifBlank { info.meaningEn },
                            fontSize = 14.sp,
                            fontWeight = FontWeight.SemiBold
                        )
                        Text(
                            "${info.strokeCount} nét · Điểm viết cao nhất: ${maxOf(entry.bestStrokeScore, lastStrokeScore)}/100",
                            fontSize = 11.5.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }
                IconButton(onClick = { onSpeak(info.character) }) {
                    Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = "Nghe", modifier = Modifier.size(20.dp))
                }
            }

            if (info.onReadings.isNotBlank() || info.kunReadings.isNotBlank()) {
                Surface(
                    shape = RoundedCornerShape(12.dp),
                    color = MaterialTheme.colorScheme.surfaceVariant,
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        if (info.onReadings.isNotBlank()) {
                            Text("On: ${info.onReadings}", fontSize = 13.sp, fontWeight = FontWeight.Medium)
                        }
                        if (info.kunReadings.isNotBlank()) {
                            Text("Kun: ${info.kunReadings}", fontSize = 13.sp, fontWeight = FontWeight.Medium)
                        }
                        if (info.radical.isNotBlank()) {
                            Text("Bộ thủ: ${info.radical}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
            }

            if (info.strokePaths.isNotBlank()) {
                KanjiStrokeDiagram(
                    strokePaths = info.strokePaths,
                    sizeDp = 152,
                    onPracticeScore = { score ->
                        if (score > lastStrokeScore) lastStrokeScore = score
                    }
                )
            }

            OutlinedButton(
                onClick = onOpenWordInDict,
                modifier = Modifier.fillMaxWidth().heightIn(min = 42.dp),
                shape = RoundedCornerShape(10.dp)
            ) {
                Text("Tra từ ghép chứa ${info.character}", fontSize = 12.5.sp)
            }

            Text(
                "Đánh giá ghi nhớ (FSRS):",
                fontSize = 12.5.sp,
                fontWeight = FontWeight.Bold,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            val ratings = listOf(
                Triple(ReviewRating.AGAIN, "Quên", kotoColors.againBg to kotoColors.againFg),
                Triple(ReviewRating.HARD, "Khó", kotoColors.hardBg to kotoColors.hardFg),
                Triple(ReviewRating.GOOD, "Nhớ", kotoColors.goodBg to kotoColors.goodFg),
                Triple(ReviewRating.EASY, "Dễ", kotoColors.easyBg to kotoColors.easyFg)
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                ratings.forEach { (rating, label, colors) ->
                    OutlinedButton(
                        onClick = {
                            val dur = (SystemClock.elapsedRealtime() - openedAtMs).coerceIn(200L, 120_000L)
                            onSubmitReview(rating, lastStrokeScore, dur)
                        },
                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                        contentPadding = PaddingValues(horizontal = 4.dp, vertical = 6.dp),
                        shape = RoundedCornerShape(10.dp),
                        colors = ButtonDefaults.outlinedButtonColors(
                            containerColor = colors.first,
                            contentColor = colors.second
                        )
                    ) {
                        Text(label, fontSize = 12.5.sp, fontWeight = FontWeight.Bold, maxLines = 1)
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
        }
    }
}
