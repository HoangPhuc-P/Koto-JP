package vn.kotojp.app.ui.screens

import android.os.SystemClock
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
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
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.CancellationException
import uniffi.kotojp_core.GrammarCardEntry
import uniffi.kotojp_core.KanaItem
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReadingPassageDetail
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import vn.kotojp.app.R
import vn.kotojp.app.state.UiState
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder

private val LEVEL_CHIPS = listOf(
    "Tất cả" to "",
    "N5" to "N5",
    "N4" to "N4",
    "N3" to "N3",
    "N2" to "N2",
    "N1" to "N1"
)

private val QUIZ_OPTION_LABELS = listOf("A", "B", "C", "D")
private val FURIGANA_TOKEN_RE = Regex("""([^\s\[\]]+)\[([^\[\]]+)\]""")

private fun formatInlineFurigana(text: String, showFurigana: Boolean): String {
    if (showFurigana) {
        return FURIGANA_TOKEN_RE.replace(text) { m -> "${m.groupValues[1]} (${m.groupValues[2]})" }
    }
    return FURIGANA_TOKEN_RE.replace(text) { m -> m.groupValues[1] }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun CoursesScreen(
    state: UiState,
    onStudyLesson: (Int) -> Unit,
    onOpenLessonVocab: (Int) -> Unit,
    modifier: Modifier = Modifier,
    initialSubTab: Int = 0,
    navNonce: Int = 0,
    onSearchGrammar: (query: String, levelFilter: String) -> Unit = { _, _ -> },
    onToggleGrammarMastered: (String) -> Unit = {},
    onGenerateGrammarQuiz: suspend (levelFilter: String, count: Int, mode: String) -> List<QuizQuestion> = { _, _, _ -> emptyList() },
    onGetDueGrammarCards: suspend (levelFilter: String) -> List<GrammarCardEntry> = { emptyList() },
    onPreviewGrammarSchedule: suspend (String) -> SchedulePreview? = { null },
    onSubmitGrammarReview: (grammarId: String, rating: ReviewRating, durationMs: Long) -> Unit = { _, _, _ -> },
    onLoadReadingPassages: (levelFilter: String) -> Unit = {},
    onGetReadingPassage: suspend (String) -> ReadingPassageDetail? = { null },
    onSubmitReadingResult: (readingId: String, score: Int, total: Int) -> Unit = { _, _, _ -> },
    onOpenWordInDict: (String) -> Unit = {},
    onSpeak: (String) -> Unit = {}
) {
    val kotoColors = LocalKotoColors.current
    var subTab by rememberSaveable { mutableIntStateOf(initialSubTab.coerceIn(0, 3)) }
    var levelFilter by rememberSaveable { mutableStateOf("") }
    var grammarQuery by rememberSaveable { mutableStateOf("") }
    var showGrammarQuiz by rememberSaveable { mutableStateOf(false) }
    var showGrammarSrs by rememberSaveable { mutableStateOf(false) }
    var selectedReadingId by rememberSaveable { mutableStateOf<String?>(null) }
    var lastHandledNavNonce by rememberSaveable { mutableIntStateOf(0) }

    LaunchedEffect(navNonce) {
        if (navNonce > lastHandledNavNonce) {
            lastHandledNavNonce = navNonce
            subTab = initialSubTab.coerceIn(0, 3)
            if (subTab == 1) onSearchGrammar(grammarQuery, levelFilter)
            if (subTab == 2) onLoadReadingPassages(levelFilter)
        }
    }

    val filteredLessons = remember(state.lessons, levelFilter) {
        if (levelFilter.isEmpty()) state.lessons
        else state.lessons.filter { it.level == levelFilter }
    }

    val filteredReadings = remember(state.readingPassages, levelFilter) {
        if (levelFilter.isEmpty()) state.readingPassages
        else state.readingPassages.filter { it.level == levelFilter }
    }

    val grammarMasteredCount = remember(state.grammarEntries, state.masteredGrammarIds) {
        state.grammarEntries.count { it.id in state.masteredGrammarIds }
    }

    Column(
        modifier = modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            SegmentedButton(
                selected = subTab == 0,
                onClick = { subTab = 0 },
                shape = SegmentedButtonDefaults.itemShape(index = 0, count = 4),
                label = { Text("Từ vựng", fontSize = 11.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis) }
            )
            SegmentedButton(
                selected = subTab == 1,
                onClick = {
                    subTab = 1
                    onSearchGrammar(grammarQuery, levelFilter)
                },
                shape = SegmentedButtonDefaults.itemShape(index = 1, count = 4),
                label = { Text("Ngữ pháp", fontSize = 11.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis) }
            )
            SegmentedButton(
                selected = subTab == 2,
                onClick = {
                    subTab = 2
                    onLoadReadingPassages(levelFilter)
                },
                shape = SegmentedButtonDefaults.itemShape(index = 2, count = 4),
                label = { Text("Đọc hiểu", fontSize = 11.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis) }
            )
            SegmentedButton(
                selected = subTab == 3,
                onClick = { subTab = 3 },
                shape = SegmentedButtonDefaults.itemShape(index = 3, count = 4),
                label = { Text("Chữ cái", fontSize = 11.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis) }
            )
        }

        if (subTab == 3) {
            KanaStarterTab(
                hiragana = state.kanaHiragana,
                katakana = state.kanaKatakana,
                onSpeak = onSpeak
            )
            return@Column
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            LEVEL_CHIPS.forEach { (lbl, lvl) ->
                FilterChip(
                    selected = levelFilter == lvl,
                    onClick = {
                        levelFilter = lvl
                        if (subTab == 1) onSearchGrammar(grammarQuery, lvl)
                        if (subTab == 2) onLoadReadingPassages(lvl)
                    },
                    label = { Text(lbl, maxLines = 1, softWrap = false) }
                )
            }
        }

        if (subTab == 2) {
            if (filteredReadings.isEmpty()) {
                Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    Text(
                        "Chưa có bài đọc hiểu cho cấp độ này.",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        fontSize = 14.sp
                    )
                }
            } else {
                LazyColumn(
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                    contentPadding = PaddingValues(bottom = 12.dp)
                ) {
                    items(
                        items = filteredReadings,
                        key = { it.id },
                        contentType = { "reading_summary" }
                    ) { item ->
                        Card(
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = if (item.completed) BorderStroke(1.dp, kotoColors.goodColor) else kotoCardBorder(),
                            shape = RoundedCornerShape(16.dp),
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { selectedReadingId = item.id }
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Surface(shape = RoundedCornerShape(999.dp), color = MaterialTheme.colorScheme.primaryContainer) {
                                        Text(
                                            text = item.level,
                                            fontSize = 11.sp,
                                            fontWeight = FontWeight.Bold,
                                            color = MaterialTheme.colorScheme.onPrimaryContainer,
                                            modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                                        )
                                    }
                                    Text(
                                        text = if (item.attempts > 0) "Cao nhất: ${item.bestScore}/${item.totalQuestions}" else "${item.questionCount} câu hỏi",
                                        fontSize = 11.5.sp,
                                        fontWeight = FontWeight.Bold,
                                        color = if (item.completed) kotoColors.goodColor else MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                                Text(item.titleJp, fontSize = 15.5.sp, fontWeight = FontWeight.Bold)
                                Text(item.titleVi, fontSize = 12.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                        }
                    }
                }
            }
            selectedReadingId?.let { rid ->
                ReadingDetailSheet(
                    readingId = rid,
                    onLoad = onGetReadingPassage,
                    onSubmit = onSubmitReadingResult,
                    onOpenWordInDict = { word ->
                        selectedReadingId = null
                        onOpenWordInDict(word)
                    },
                    onSpeak = onSpeak,
                    onDismiss = { selectedReadingId = null }
                )
            }
            return@Column
        }

        if (subTab == 1) {
            val gTotal = state.grammarEntries.size
            val gPct = if (gTotal > 0) grammarMasteredCount.toFloat() / gTotal.toFloat() else 0f
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(14.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            text = "Tiến độ ngữ pháp: $grammarMasteredCount/$gTotal mẫu đã thuộc",
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Bold,
                            color = kotoColors.accentText
                        )
                        Text(
                            text = "${(gPct * 100f).toInt()}%",
                            fontSize = 12.sp,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    LinearProgressIndicator(
                        progress = { gPct },
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(6.dp)
                            .clip(RoundedCornerShape(999.dp))
                    )
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Button(
                            onClick = { showGrammarSrs = true },
                            modifier = Modifier.weight(1f).heightIn(min = 44.dp),
                            contentPadding = PaddingValues(horizontal = 8.dp),
                            shape = RoundedCornerShape(10.dp)
                        ) {
                            Text(
                                text = "Ôn Ngữ pháp (${state.grammarDueCount})",
                                fontSize = 12.sp,
                                fontWeight = FontWeight.Bold,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                        OutlinedButton(
                            onClick = { showGrammarQuiz = true },
                            modifier = Modifier.weight(1f).heightIn(min = 44.dp),
                            contentPadding = PaddingValues(horizontal = 8.dp),
                            shape = RoundedCornerShape(10.dp)
                        ) {
                            Text(
                                text = "Trắc nghiệm",
                                fontSize = 12.sp,
                                fontWeight = FontWeight.Bold,
                                maxLines = 1
                            )
                        }
                    }
                }
            }

            OutlinedTextField(
                value = grammarQuery,
                onValueChange = {
                    grammarQuery = it
                    onSearchGrammar(it, levelFilter)
                },
                placeholder = { Text("Tìm ngữ pháp: てから, mặc dù, bakari...", fontSize = 13.sp) },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(14.dp)
            )
            if (state.grammarEntries.isEmpty()) {
                Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    Text(
                        "Không tìm thấy mẫu ngữ pháp phù hợp.",
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        fontSize = 14.sp
                    )
                }
            } else {
                LazyColumn(
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                    contentPadding = PaddingValues(bottom = 12.dp)
                ) {
                    items(
                        items = state.grammarEntries,
                        key = { it.id },
                        contentType = { "grammar_card" }
                    ) { g ->
                        val isMastered = g.id in state.masteredGrammarIds
                        val (lvlBg, lvlFg) = when (g.level) {
                            "N5" -> kotoColors.n5Bg to kotoColors.n5Fg
                            "N4" -> kotoColors.n4Bg to kotoColors.n4Fg
                            "N2" -> kotoColors.n2Bg to kotoColors.n2Fg
                            "N1" -> kotoColors.n1Bg to kotoColors.n1Fg
                            else -> kotoColors.easyBg to kotoColors.easyFg
                        }
                        Card(
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = if (isMastered) BorderStroke(1.dp, kotoColors.goodColor) else kotoCardBorder(),
                            shape = RoundedCornerShape(16.dp)
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Row(
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        modifier = Modifier.weight(1f)
                                    ) {
                                        Surface(shape = RoundedCornerShape(999.dp), color = lvlBg) {
                                            Text(
                                                text = g.level,
                                                fontSize = 11.sp,
                                                fontWeight = FontWeight.Bold,
                                                color = lvlFg,
                                                modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                                            )
                                        }
                                        Text(
                                            text = g.pattern,
                                            fontSize = 16.sp,
                                            fontWeight = FontWeight.Bold,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis
                                        )
                                    }
                                    FilterChip(
                                        selected = isMastered,
                                        onClick = { onToggleGrammarMastered(g.id) },
                                        leadingIcon = {
                                            Icon(
                                                painterResource(R.drawable.ic_ui_check),
                                                contentDescription = null,
                                                modifier = Modifier.size(14.dp)
                                            )
                                        },
                                        label = {
                                            Text(
                                                if (isMastered) "Đã thuộc" else "Đánh dấu",
                                                fontSize = 11.sp,
                                                maxLines = 1,
                                                softWrap = false
                                            )
                                        }
                                    )
                                }
                                if (g.romaji.isNotBlank()) {
                                    Text(
                                        text = g.romaji,
                                        fontSize = 11.5.sp,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                                Text(
                                    text = g.meaningVi,
                                    fontWeight = FontWeight.SemiBold,
                                    color = kotoColors.accentText,
                                    fontSize = 14.sp
                                )
                                Surface(
                                    shape = RoundedCornerShape(8.dp),
                                    color = MaterialTheme.colorScheme.surfaceVariant
                                ) {
                                    Text(
                                        text = "Cấu trúc: ${g.formation}",
                                        fontSize = 12.sp,
                                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp)
                                    )
                                }
                                Text(
                                    text = g.explanationVi,
                                    fontSize = 12.5.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                                Surface(
                                    shape = RoundedCornerShape(10.dp),
                                    color = MaterialTheme.colorScheme.surfaceVariant,
                                    modifier = Modifier.fillMaxWidth()
                                ) {
                                    Row(
                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        Column(modifier = Modifier.weight(1f)) {
                                            Text(g.exampleJp, fontWeight = FontWeight.SemiBold, fontSize = 13.5.sp)
                                            Text(g.exampleVi, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                        }
                                        IconButton(onClick = { onSpeak(g.exampleJp) }, modifier = Modifier.size(34.dp)) {
                                            Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = "Nghe", modifier = Modifier.size(17.dp))
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if (showGrammarQuiz) {
                GrammarQuizSheet(
                    levelFilter = levelFilter,
                    onGenerate = onGenerateGrammarQuiz,
                    onDismiss = { showGrammarQuiz = false }
                )
            }
            if (showGrammarSrs) {
                GrammarSrsReviewSheet(
                    levelFilter = levelFilter,
                    onLoadDue = onGetDueGrammarCards,
                    onPreview = onPreviewGrammarSchedule,
                    onSubmitReview = onSubmitGrammarReview,
                    onSpeak = onSpeak,
                    onDismiss = { showGrammarSrs = false }
                )
            }
            return@Column
        }

        if (filteredLessons.isEmpty()) {
            Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text(
                    "Chưa có dữ liệu bài học.",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    fontSize = 14.sp
                )
            }
        } else {
            LazyColumn(
                verticalArrangement = Arrangement.spacedBy(10.dp),
                contentPadding = PaddingValues(bottom = 12.dp)
            ) {
                items(
                    items = filteredLessons,
                    key = { it.lesson },
                    contentType = { "course_card" }
                ) { l ->
                    val pct = if (l.total > 0) l.mastered.toFloat() / l.total.toFloat() else 0f
                    val pctInt = (pct * 100f).toInt()
                    val (lvlBg, lvlFg) = when (l.level) {
                        "N5" -> kotoColors.n5Bg to kotoColors.n5Fg
                        "N4" -> kotoColors.n4Bg to kotoColors.n4Fg
                        "N2" -> kotoColors.n2Bg to kotoColors.n2Fg
                        "N1" -> kotoColors.n1Bg to kotoColors.n1Fg
                        else -> kotoColors.easyBg to kotoColors.easyFg
                    }
                    Card(
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                        border = kotoCardBorder(),
                        shape = RoundedCornerShape(16.dp)
                    ) {
                        Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Row(
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text("Bài ${l.lesson}", fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                                    Surface(shape = RoundedCornerShape(999.dp), color = lvlBg) {
                                        Text(
                                            text = l.level,
                                            fontSize = 11.sp,
                                            fontWeight = FontWeight.Bold,
                                            color = lvlFg,
                                            modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                                        )
                                    }
                                }
                                Text(
                                    "${l.mastered}/${l.total} ($pctInt%)",
                                    fontSize = 12.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                            Text(l.title, fontWeight = FontWeight.SemiBold, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            LinearProgressIndicator(
                                progress = { pct },
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(6.dp)
                                    .clip(RoundedCornerShape(999.dp))
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp)
                            ) {
                                OutlinedButton(
                                    onClick = { onOpenLessonVocab(l.lesson) },
                                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                                    contentPadding = PaddingValues(horizontal = 8.dp),
                                    shape = RoundedCornerShape(10.dp)
                                ) {
                                    Text("Xem từ", fontSize = 13.sp, maxLines = 1, softWrap = false)
                                }
                                if (l.due > 0) {
                                    Button(
                                        onClick = { onStudyLesson(l.lesson) },
                                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                                        contentPadding = PaddingValues(horizontal = 8.dp),
                                        shape = RoundedCornerShape(10.dp)
                                    ) {
                                        Text("Ôn thẻ (${l.due})", fontSize = 13.sp, maxLines = 1, softWrap = false)
                                    }
                                } else {
                                    OutlinedButton(
                                        onClick = { onStudyLesson(l.lesson) },
                                        modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                                        contentPadding = PaddingValues(horizontal = 8.dp),
                                        shape = RoundedCornerShape(10.dp)
                                    ) {
                                        Text("Ôn lại bài", fontSize = 13.sp, maxLines = 1, softWrap = false)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun KanaStarterTab(
    hiragana: List<KanaItem>,
    katakana: List<KanaItem>,
    onSpeak: (String) -> Unit
) {
    var scriptIdx by rememberSaveable { mutableIntStateOf(0) } // 0 = Hiragana, 1 = Katakana
    var selectedKana by remember(scriptIdx) { mutableStateOf<KanaItem?>(null) }
    var showKanaQuiz by remember { mutableStateOf(false) }
    val kotoColors = LocalKotoColors.current

    val activeList = if (scriptIdx == 0) hiragana else katakana
    val grouped = remember(activeList) {
        activeList.groupBy { it.groupName.ifBlank { "Cơ bản" } }.entries.toList()
    }

    Column(modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            FilterChip(
                selected = scriptIdx == 0,
                onClick = { scriptIdx = 0 },
                label = { Text("Hiragana (${hiragana.size})", maxLines = 1, softWrap = false) }
            )
            FilterChip(
                selected = scriptIdx == 1,
                onClick = { scriptIdx = 1 },
                label = { Text("Katakana (${katakana.size})", maxLines = 1, softWrap = false) }
            )
            Spacer(Modifier.weight(1f))
            Button(
                onClick = { showKanaQuiz = true },
                enabled = activeList.size >= 4,
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                shape = RoundedCornerShape(10.dp)
            ) {
                Icon(painterResource(R.drawable.ic_ui_quiz), contentDescription = null, modifier = Modifier.size(15.dp))
                Spacer(Modifier.width(4.dp))
                Text("Luyện", fontSize = 12.5.sp, fontWeight = FontWeight.Bold, maxLines = 1)
            }
        }

        selectedKana?.let { item ->
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
                shape = RoundedCornerShape(14.dp),
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier.padding(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    Text(
                        item.kana,
                        fontSize = 32.sp,
                        fontWeight = FontWeight.ExtraBold,
                        color = MaterialTheme.colorScheme.onPrimaryContainer
                    )
                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            "${item.romaji.uppercase()} · ${item.groupName}",
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onPrimaryContainer
                        )
                        Text(
                            item.mnemonicVi.ifBlank { "Chạm lại để nghe phát âm tiếng Nhật." },
                            fontSize = 12.5.sp,
                            color = MaterialTheme.colorScheme.onPrimaryContainer
                        )
                    }
                    IconButton(onClick = { onSpeak(item.kana) }) {
                        Icon(
                            painterResource(R.drawable.ic_ui_speaker),
                            contentDescription = "Nghe",
                            tint = MaterialTheme.colorScheme.onPrimaryContainer
                        )
                    }
                }
            }
        }

        if (activeList.isEmpty()) {
            Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text("Chưa có dữ liệu bảng chữ cái.", color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        } else {
            LazyColumn(
                verticalArrangement = Arrangement.spacedBy(8.dp),
                contentPadding = PaddingValues(bottom = 14.dp)
            ) {
                grouped.forEach { (groupTitle, itemsInGroup) ->
                    item(key = "kana_hdr_${scriptIdx}_$groupTitle", contentType = "kana_header") {
                        Text(
                            text = groupTitle,
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.ExtraBold,
                            color = kotoColors.accentText,
                            modifier = Modifier.padding(top = 6.dp, bottom = 2.dp)
                        )
                    }
                    val rows = itemsInGroup.chunked(5)
                    items(
                        items = rows,
                        key = { row -> "kana_row_${scriptIdx}_${groupTitle}_${row.first().kana}" },
                        contentType = { "kana_row" }
                    ) { row ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            row.forEach { k ->
                                val isSel = selectedKana?.kana == k.kana
                                Card(
                                    modifier = Modifier
                                        .weight(1f)
                                        .clickable {
                                            selectedKana = k
                                            onSpeak(k.kana)
                                        },
                                    colors = CardDefaults.cardColors(
                                        containerColor = if (isSel) MaterialTheme.colorScheme.primaryContainer
                                        else MaterialTheme.colorScheme.surface
                                    ),
                                    border = if (isSel) BorderStroke(1.5.dp, MaterialTheme.colorScheme.primary) else kotoCardBorder(),
                                    shape = RoundedCornerShape(12.dp)
                                ) {
                                    Column(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(vertical = 8.dp, horizontal = 4.dp),
                                        horizontalAlignment = Alignment.CenterHorizontally,
                                        verticalArrangement = Arrangement.spacedBy(2.dp)
                                    ) {
                                        Text(
                                            k.kana,
                                            fontSize = 22.sp,
                                            fontWeight = FontWeight.Bold,
                                            color = if (isSel) MaterialTheme.colorScheme.onPrimaryContainer
                                            else MaterialTheme.colorScheme.onSurface
                                        )
                                        Text(
                                            k.romaji,
                                            fontSize = 11.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            color = if (isSel) MaterialTheme.colorScheme.onPrimaryContainer
                                            else kotoColors.accentText
                                        )
                                    }
                                }
                            }
                            repeat((5 - row.size).coerceAtLeast(0)) {
                                Spacer(Modifier.weight(1f))
                            }
                        }
                    }
                }
            }
        }
    }

    if (showKanaQuiz && activeList.size >= 4) {
        KanaMiniQuizSheet(
            scriptName = if (scriptIdx == 0) "Hiragana" else "Katakana",
            kanaList = activeList,
            onSpeak = onSpeak,
            onDismiss = { showKanaQuiz = false }
        )
    }
}

private data class KanaQuizItem(
    val target: KanaItem,
    val options: List<String>,
    val correctIndex: Int
)

private fun buildKanaQuiz(pool: List<KanaItem>, count: Int = 10): List<KanaQuizItem> {
    if (pool.size < 4) return emptyList()
    val targets = pool.shuffled().take(count.coerceAtMost(pool.size))
    return targets.map { t ->
        val distractors = pool
            .filter { it.romaji != t.romaji }
            .map { it.romaji }
            .distinct()
            .shuffled()
            .take(3)
        val opts = (distractors + t.romaji).shuffled()
        KanaQuizItem(target = t, options = opts, correctIndex = opts.indexOf(t.romaji))
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun KanaMiniQuizSheet(
    scriptName: String,
    kanaList: List<KanaItem>,
    onSpeak: (String) -> Unit,
    onDismiss: () -> Unit
) {
    var nonce by remember { mutableIntStateOf(0) }
    val questions = remember(kanaList, nonce) { buildKanaQuiz(kanaList, 10) }
    var idx by remember(nonce) { mutableIntStateOf(0) }
    var score by remember(nonce) { mutableIntStateOf(0) }
    var chosenIdx by remember(nonce) { mutableIntStateOf(-1) }
    val kotoColors = LocalKotoColors.current

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Text("Luyện nhận diện $scriptName", fontWeight = FontWeight.Bold, fontSize = 18.sp)
            val q = questions.getOrNull(idx)
            if (q == null) {
                val pct = if (questions.isNotEmpty()) (score * 100) / questions.size else 0
                Card(
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
                    shape = RoundedCornerShape(16.dp),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(
                        modifier = Modifier.padding(20.dp).fillMaxWidth(),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Text("Hoàn thành!", fontSize = 18.sp, fontWeight = FontWeight.Bold)
                        Text(
                            "$score / ${questions.size} câu đúng ($pct%)",
                            fontSize = 22.sp,
                            fontWeight = FontWeight.ExtraBold,
                            color = kotoColors.accentText
                        )
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = onDismiss, modifier = Modifier.weight(1f)) { Text("Đóng") }
                    Button(onClick = { nonce += 1 }, modifier = Modifier.weight(1f)) { Text("Làm bộ mới") }
                }
            } else {
                val answered = chosenIdx != -1
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                    Text("Câu ${idx + 1}/${questions.size}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Text("Điểm: $score", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                }
                Card(
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
                    shape = RoundedCornerShape(16.dp),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(
                        modifier = Modifier.padding(20.dp).fillMaxWidth(),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Text(q.target.kana, fontSize = 54.sp, fontWeight = FontWeight.ExtraBold)
                        OutlinedButton(onClick = { onSpeak(q.target.kana) }) {
                            Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(4.dp))
                            Text("Nghe phát âm", fontSize = 12.sp)
                        }
                    }
                }
                q.options.chunked(2).forEachIndexed { rowIdx, pair ->
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        pair.forEachIndexed { colIdx, opt ->
                            val oIdx = rowIdx * 2 + colIdx
                            val isCorrect = oIdx == q.correctIndex
                            val isChosen = oIdx == chosenIdx
                            val bg = when {
                                !answered -> MaterialTheme.colorScheme.surface
                                isCorrect -> kotoColors.goodBg
                                isChosen -> kotoColors.againBg
                                else -> Color.Transparent
                            }
                            val border = when {
                                !answered -> kotoColors.borderStrong
                                isCorrect -> kotoColors.goodColor
                                isChosen -> kotoColors.againColor
                                else -> MaterialTheme.colorScheme.outlineVariant
                            }
                            OutlinedButton(
                                onClick = {
                                    if (!answered) {
                                        chosenIdx = oIdx
                                        if (isCorrect) score += 1
                                        onSpeak(q.target.kana)
                                    }
                                },
                                modifier = Modifier.weight(1f).heightIn(min = 50.dp),
                                shape = RoundedCornerShape(12.dp),
                                border = BorderStroke(if (answered && (isCorrect || isChosen)) 2.dp else 1.dp, border),
                                colors = ButtonDefaults.outlinedButtonColors(containerColor = bg)
                            ) {
                                Text(opt, fontSize = 16.sp, fontWeight = FontWeight.Bold)
                            }
                        }
                    }
                }
                if (answered) {
                    Text(
                        text = if (q.target.mnemonicVi.isNotBlank()) "Mẹo nhớ: ${q.target.mnemonicVi}"
                        else "Đáp án: ${q.target.kana} = ${q.target.romaji}",
                        fontSize = 12.5.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    Button(
                        onClick = {
                            idx += 1
                            chosenIdx = -1
                        },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                    ) {
                        Text(if (idx + 1 == questions.size) "Xem kết quả" else "Câu tiếp theo")
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
        }
    }
}
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun GrammarQuizSheet(
    levelFilter: String,
    onGenerate: suspend (levelFilter: String, count: Int, mode: String) -> List<QuizQuestion>,
    onDismiss: () -> Unit
) {
    var nonce by remember { mutableIntStateOf(0) }
    var quizMode by remember { mutableStateOf("meaning") }
    var loading by remember { mutableStateOf(true) }
    var questions by remember { mutableStateOf<List<QuizQuestion>>(emptyList()) }
    var idx by remember(levelFilter, nonce, quizMode) { mutableIntStateOf(0) }
    var score by remember(levelFilter, nonce, quizMode) { mutableIntStateOf(0) }
    var selectedIdx by remember(levelFilter, nonce, quizMode) { mutableIntStateOf(-1) }
    val kotoColors = LocalKotoColors.current

    LaunchedEffect(levelFilter, nonce, quizMode) {
        loading = true
        try {
            questions = onGenerate(levelFilter, 10, quizMode)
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
                .navigationBarsPadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Text(
                text = if (levelFilter.isBlank()) "Trắc nghiệm Ngữ pháp" else "Trắc nghiệm Ngữ pháp $levelFilter",
                fontWeight = FontWeight.Bold,
                fontSize = 18.sp
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(
                    selected = quizMode == "meaning",
                    onClick = { quizMode = "meaning" },
                    label = { Text("Chọn nghĩa", maxLines = 1, softWrap = false) }
                )
                FilterChip(
                    selected = quizMode == "fill_blank",
                    onClick = { quizMode = "fill_blank" },
                    label = { Text("Điền vào câu", maxLines = 1, softWrap = false) }
                )
            }
            if (loading) {
                Box(modifier = Modifier.fillMaxWidth().padding(vertical = 32.dp), contentAlignment = Alignment.Center) {
                    CircularProgressIndicator()
                }
            } else {
                val q = questions.getOrNull(idx)
                if (q == null) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(vertical = 12.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        if (questions.isEmpty()) {
                            Text("Chưa đủ câu hỏi ngữ pháp cho cấp độ này.", textAlign = TextAlign.Center)
                        } else {
                            val pct = (score * 100) / questions.size.coerceAtLeast(1)
                            Text("Hoàn thành!", fontSize = 18.sp, fontWeight = FontWeight.Bold)
                            Text(
                                "$score / ${questions.size} câu đúng ($pct%)",
                                fontSize = 22.sp,
                                fontWeight = FontWeight.ExtraBold,
                                color = kotoColors.accentText
                            )
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = onDismiss, modifier = Modifier.weight(1f)) { Text("Đóng") }
                            Button(onClick = { nonce += 1 }, modifier = Modifier.weight(1f)) { Text("Làm bộ mới") }
                        }
                    }
                } else {
                    val answered = selectedIdx != -1
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text("Câu ${idx + 1}/${questions.size}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Text("Điểm: $score", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                    }
                    Text(q.prompt, fontSize = 21.sp, fontWeight = FontWeight.Bold, lineHeight = 28.sp)
                    if (q.subPrompt.isNotBlank()) {
                        Text(q.subPrompt, fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    q.options.forEachIndexed { oIdx, opt ->
                        val isCorrect = oIdx == q.correctIndex
                        val isChosen = oIdx == selectedIdx
                        val bg = when {
                            !answered -> MaterialTheme.colorScheme.surfaceVariant
                            isCorrect -> kotoColors.goodBg
                            isChosen -> kotoColors.againBg
                            else -> Color.Transparent
                        }
                        val border = when {
                            !answered -> kotoColors.borderStrong
                            isCorrect -> kotoColors.goodColor
                            isChosen -> kotoColors.againColor
                            else -> MaterialTheme.colorScheme.outlineVariant
                        }
                        OutlinedButton(
                            onClick = {
                                if (!answered) {
                                    selectedIdx = oIdx
                                    if (isCorrect) score += 1
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp),
                            border = BorderStroke(if (answered && (isCorrect || isChosen)) 2.dp else 1.dp, border),
                            colors = ButtonDefaults.outlinedButtonColors(containerColor = bg)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp)
                            ) {
                                Surface(shape = RoundedCornerShape(6.dp), color = MaterialTheme.colorScheme.surface) {
                                    Text(
                                        QUIZ_OPTION_LABELS.getOrElse(oIdx) { "${oIdx + 1}" },
                                        fontSize = 11.sp,
                                        fontWeight = FontWeight.Bold,
                                        modifier = Modifier.padding(horizontal = 7.dp, vertical = 3.dp)
                                    )
                                }
                                Text(opt, modifier = Modifier.weight(1f), textAlign = TextAlign.Start, fontWeight = FontWeight.SemiBold)
                            }
                        }
                    }
                    if (answered) {
                        val ok = selectedIdx == q.correctIndex
                        Surface(
                            shape = RoundedCornerShape(10.dp),
                            color = if (ok) kotoColors.goodBg else kotoColors.againBg,
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Text(
                                text = if (ok) "Chính xác!" else "Chưa đúng — Đáp án đúng: ${q.correctAnswer}",
                                fontSize = 13.sp,
                                fontWeight = FontWeight.Bold,
                                color = if (ok) kotoColors.goodFg else kotoColors.againFg,
                                modifier = Modifier.padding(10.dp)
                            )
                        }
                        Button(
                            onClick = {
                                idx += 1
                                selectedIdx = -1
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                        ) {
                            Text(if (idx + 1 == questions.size) "Xem kết quả" else "Câu tiếp theo")
                        }
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun GrammarSrsReviewSheet(
    levelFilter: String,
    onLoadDue: suspend (String) -> List<GrammarCardEntry>,
    onPreview: suspend (String) -> SchedulePreview?,
    onSubmitReview: (String, ReviewRating, Long) -> Unit,
    onSpeak: (String) -> Unit,
    onDismiss: () -> Unit
) {
    var loading by remember { mutableStateOf(true) }
    var cards by remember { mutableStateOf<List<GrammarCardEntry>>(emptyList()) }
    var idx by remember { mutableIntStateOf(0) }
    var flipped by remember { mutableStateOf(false) }
    var submittingForIdx by remember { mutableIntStateOf(-1) }
    var cardShownAtMs by remember { mutableLongStateOf(SystemClock.elapsedRealtime()) }
    var preview by remember { mutableStateOf<SchedulePreview?>(null) }
    val kotoColors = LocalKotoColors.current

    LaunchedEffect(levelFilter) {
        loading = true
        try {
            cards = onLoadDue(levelFilter)
            idx = 0
            flipped = false
            submittingForIdx = -1
            cardShownAtMs = SystemClock.elapsedRealtime()
        } catch (e: CancellationException) {
            throw e
        } catch (_: Exception) {
            cards = emptyList()
        } finally {
            loading = false
        }
    }

    val current = cards.getOrNull(idx)
    LaunchedEffect(current?.entry?.id) {
        val gid = current?.entry?.id
        submittingForIdx = -1
        cardShownAtMs = SystemClock.elapsedRealtime()
        preview = if (gid != null) onPreview(gid) else null
    }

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
            Text("Ôn Ngữ pháp (SRS)", fontWeight = FontWeight.ExtraBold, fontSize = 18.sp)
            when {
                loading -> Box(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 28.dp),
                    contentAlignment = Alignment.Center
                ) { CircularProgressIndicator() }

                current == null -> {
                    Text(
                        if (cards.isEmpty()) "Không còn mẫu ngữ pháp đến hạn ôn!"
                        else "Hoàn thành phiên ôn ${cards.size} mẫu ngữ pháp!",
                        fontWeight = FontWeight.SemiBold,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.fillMaxWidth()
                    )
                    Button(onClick = onDismiss, modifier = Modifier.fillMaxWidth()) { Text("Đóng") }
                }

                else -> {
                    val g = current.entry
                    Text("${idx + 1}/${cards.size} · ${g.level}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Card(
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
                        shape = RoundedCornerShape(16.dp),
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Column(
                            modifier = Modifier.padding(16.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Text(g.pattern, fontSize = 24.sp, fontWeight = FontWeight.ExtraBold)
                            if (g.formation.isNotBlank()) {
                                Text("Cấu trúc: ${g.formation}", fontSize = 12.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                            if (flipped) {
                                Text(g.meaningVi, fontSize = 16.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                                Text(g.explanationVi, fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    modifier = Modifier.fillMaxWidth()
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(g.exampleJp, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                                        Text(g.exampleVi, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                    IconButton(onClick = { onSpeak(g.exampleJp) }) {
                                        Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = "Nghe", modifier = Modifier.size(18.dp))
                                    }
                                }
                            }
                        }
                    }

                    if (!flipped) {
                        Button(
                            onClick = { flipped = true },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                        ) { Text("Hiện đáp án") }
                    } else {
                        val ratings = listOf(
                            Triple(ReviewRating.AGAIN, "Quên", preview?.againLabel ?: "1 phút"),
                            Triple(ReviewRating.HARD, "Khó", preview?.hardLabel ?: "10 phút"),
                            Triple(ReviewRating.GOOD, "Nhớ", preview?.goodLabel ?: "1 ngày"),
                            Triple(ReviewRating.EASY, "Dễ", preview?.easyLabel ?: "4 ngày")
                        )
                        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            ratings.forEach { (rating, label, sub) ->
                                OutlinedButton(
                                    onClick = {
                                        if (!flipped || submittingForIdx == idx) return@OutlinedButton
                                        submittingForIdx = idx
                                        val elapsed = (SystemClock.elapsedRealtime() - cardShownAtMs).coerceIn(200L, 120_000L)
                                        onSubmitReview(g.id, rating, elapsed)
                                        idx += 1
                                        flipped = false
                                    },
                                    modifier = Modifier.weight(1f).heightIn(min = 52.dp),
                                    contentPadding = PaddingValues(horizontal = 4.dp, vertical = 6.dp),
                                    shape = RoundedCornerShape(10.dp)
                                ) {
                                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                                        Text(label, fontSize = 12.sp, fontWeight = FontWeight.Bold, maxLines = 1)
                                        Text(sub, fontSize = 10.sp, maxLines = 1)
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Spacer(Modifier.height(10.dp))
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
private fun ReadingDetailSheet(
    readingId: String,
    onLoad: suspend (String) -> ReadingPassageDetail?,
    onSubmit: (readingId: String, score: Int, total: Int) -> Unit,
    onOpenWordInDict: (String) -> Unit,
    onSpeak: (String) -> Unit,
    onDismiss: () -> Unit
) {
    var loading by remember { mutableStateOf(true) }
    var detail by remember { mutableStateOf<ReadingPassageDetail?>(null) }
    var showFurigana by remember { mutableStateOf(true) }
    var showTranslation by remember { mutableStateOf(false) }
    var answers by remember { mutableStateOf<Map<Int, Int>>(emptyMap()) }
    var submitted by remember { mutableStateOf(false) }
    val kotoColors = LocalKotoColors.current

    LaunchedEffect(readingId) {
        loading = true
        try {
            detail = onLoad(readingId)
            answers = emptyMap()
            submitted = false
        } catch (e: CancellationException) {
            throw e
        } catch (_: Exception) {
            detail = null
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
                .navigationBarsPadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            val d = detail
            when {
                loading -> Box(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 32.dp),
                    contentAlignment = Alignment.Center
                ) { CircularProgressIndicator() }

                d == null -> {
                    Text("Không thể tải nội dung bài đọc.")
                    Button(onClick = onDismiss, modifier = Modifier.fillMaxWidth()) { Text("Đóng") }
                }

                else -> {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text("${d.level} · ${d.titleJp}", fontSize = 17.sp, fontWeight = FontWeight.ExtraBold)
                            Text(d.titleVi, fontSize = 12.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        IconButton(onClick = { onSpeak(d.passageJp) }) {
                            Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = "Nghe đoạn văn", modifier = Modifier.size(19.dp))
                        }
                    }

                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        FilterChip(
                            selected = showFurigana,
                            onClick = { showFurigana = !showFurigana },
                            label = { Text("Furigana", maxLines = 1) }
                        )
                        FilterChip(
                            selected = showTranslation,
                            onClick = { showTranslation = !showTranslation },
                            label = { Text("Bản dịch", maxLines = 1) }
                        )
                    }

                    Surface(
                        shape = RoundedCornerShape(14.dp),
                        color = MaterialTheme.colorScheme.surfaceVariant,
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Text(
                            text = formatInlineFurigana(d.passageFurigana.ifBlank { d.passageJp }, showFurigana),
                            fontSize = 15.sp,
                            lineHeight = 24.sp,
                            modifier = Modifier.padding(14.dp)
                        )
                    }

                    if (showTranslation) {
                        Surface(
                            shape = RoundedCornerShape(12.dp),
                            color = MaterialTheme.colorScheme.primaryContainer,
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Text(
                                text = d.translationVi,
                                fontSize = 13.5.sp,
                                lineHeight = 20.sp,
                                color = MaterialTheme.colorScheme.onPrimaryContainer,
                                modifier = Modifier.padding(12.dp)
                            )
                        }
                    }

                    if (d.keyVocab.isNotEmpty()) {
                        Text("Từ vựng trọng tâm (chạm để tra):", fontSize = 12.5.sp, fontWeight = FontWeight.SemiBold)
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                            verticalArrangement = Arrangement.spacedBy(4.dp)
                        ) {
                            d.keyVocab.forEach { word ->
                                FilterChip(
                                    selected = false,
                                    onClick = { onOpenWordInDict(word) },
                                    label = { Text(word, fontSize = 12.sp) }
                                )
                            }
                        }
                    }

                    d.questions.forEachIndexed { qIdx, q ->
                        val chosen = answers[qIdx]
                        Card(
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                            border = kotoCardBorder(),
                            shape = RoundedCornerShape(14.dp),
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Câu ${qIdx + 1}: ${q.questionJp}", fontWeight = FontWeight.Bold, fontSize = 14.sp)
                                if (q.questionVi.isNotBlank()) {
                                    Text(q.questionVi, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                                q.options.forEachIndexed { oIdx, opt ->
                                    val isCorrect = oIdx == q.correctIndex
                                    val isChosen = chosen == oIdx
                                    val bg = when {
                                        !submitted -> if (isChosen) MaterialTheme.colorScheme.primaryContainer else Color.Transparent
                                        isCorrect -> kotoColors.goodBg
                                        isChosen -> kotoColors.againBg
                                        else -> Color.Transparent
                                    }
                                    OutlinedButton(
                                        onClick = {
                                            if (!submitted) answers = answers + (qIdx to oIdx)
                                        },
                                        modifier = Modifier.fillMaxWidth(),
                                        colors = ButtonDefaults.outlinedButtonColors(containerColor = bg)
                                    ) {
                                        Text(opt, modifier = Modifier.fillMaxWidth(), textAlign = TextAlign.Start, fontSize = 13.sp)
                                    }
                                }
                                if (submitted && q.explanationVi.isNotBlank()) {
                                    Text(
                                        "Giải thích: ${q.explanationVi}",
                                        fontSize = 12.sp,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                            }
                        }
                    }

                    if (!submitted) {
                        Button(
                            onClick = {
                                val score = d.questions.indices.count { i -> answers[i] == d.questions[i].correctIndex }
                                submitted = true
                                onSubmit(d.id, score, d.questions.size)
                            },
                            enabled = answers.size >= d.questions.size,
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                        ) {
                            Text("Chấm điểm bài đọc")
                        }
                    } else {
                        val score = d.questions.indices.count { i -> answers[i] == d.questions[i].correctIndex }
                        Text(
                            "Kết quả: $score/${d.questions.size} câu đúng!",
                            fontSize = 16.sp,
                            fontWeight = FontWeight.ExtraBold,
                            color = kotoColors.accentText
                        )
                        OutlinedButton(onClick = onDismiss, modifier = Modifier.fillMaxWidth()) { Text("Đóng") }
                    }
                }
            }
            Spacer(Modifier.height(10.dp))
        }
    }
}
