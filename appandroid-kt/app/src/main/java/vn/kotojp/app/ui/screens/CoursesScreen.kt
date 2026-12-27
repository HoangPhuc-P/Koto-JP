package vn.kotojp.app.ui.screens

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
import uniffi.kotojp_core.KanaItem
import uniffi.kotojp_core.QuizQuestion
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

@OptIn(ExperimentalMaterial3Api::class)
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
    onGenerateGrammarQuiz: suspend (levelFilter: String, count: Int) -> List<QuizQuestion> = { _, _ -> emptyList() },
    onSpeak: (String) -> Unit = {}
) {
    val kotoColors = LocalKotoColors.current
    var subTab by rememberSaveable { mutableIntStateOf(initialSubTab.coerceIn(0, 2)) }
    var levelFilter by rememberSaveable { mutableStateOf("") }
    var grammarQuery by rememberSaveable { mutableStateOf("") }
    var showGrammarQuiz by remember { mutableStateOf(false) }

    LaunchedEffect(navNonce) {
        if (navNonce > 0) {
            subTab = initialSubTab.coerceIn(0, 2)
            if (subTab == 1) onSearchGrammar(grammarQuery, levelFilter)
        }
    }

    val filteredLessons = remember(state.lessons, levelFilter) {
        if (levelFilter.isEmpty()) state.lessons
        else state.lessons.filter { it.level == levelFilter }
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
                shape = SegmentedButtonDefaults.itemShape(index = 0, count = 3),
                label = { Text("Từ vựng", fontSize = 12.sp, maxLines = 1, softWrap = false) }
            )
            SegmentedButton(
                selected = subTab == 1,
                onClick = {
                    subTab = 1
                    onSearchGrammar(grammarQuery, levelFilter)
                },
                shape = SegmentedButtonDefaults.itemShape(index = 1, count = 3),
                label = { Text("Ngữ pháp", fontSize = 12.sp, maxLines = 1, softWrap = false) }
            )
            SegmentedButton(
                selected = subTab == 2,
                onClick = { subTab = 2 },
                shape = SegmentedButtonDefaults.itemShape(index = 2, count = 3),
                label = { Text("Bảng chữ cái", fontSize = 12.sp, maxLines = 1, softWrap = false) }
            )
        }

        if (subTab == 2) {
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
                    },
                    label = { Text(lbl, maxLines = 1, softWrap = false) }
                )
            }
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
                    Button(
                        onClick = { showGrammarQuiz = true },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 44.dp),
                        shape = RoundedCornerShape(10.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_quiz), contentDescription = null, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(6.dp))
                        Text(
                            text = if (levelFilter.isBlank()) "Luyện trắc nghiệm Ngữ pháp" else "Luyện trắc nghiệm Ngữ pháp $levelFilter",
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Bold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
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
    onGenerate: suspend (levelFilter: String, count: Int) -> List<QuizQuestion>,
    onDismiss: () -> Unit
) {
    var nonce by remember { mutableIntStateOf(0) }
    var loading by remember { mutableStateOf(true) }
    var questions by remember { mutableStateOf<List<QuizQuestion>>(emptyList()) }
    var idx by remember(nonce) { mutableIntStateOf(0) }
    var score by remember(nonce) { mutableIntStateOf(0) }
    var selectedIdx by remember(nonce) { mutableIntStateOf(-1) }
    val kotoColors = LocalKotoColors.current

    LaunchedEffect(levelFilter, nonce) {
        loading = true
        questions = onGenerate(levelFilter, 10)
        loading = false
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
