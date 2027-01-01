package vn.kotojp.app.ui.screens.courses

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.FilterChip
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.kotojp_core.GrammarCardEntry
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReadingPassageDetail
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import vn.kotojp.app.state.UiState

internal val LEVEL_CHIPS = listOf(
    "Tất cả" to "",
    "N5" to "N5",
    "N4" to "N4",
    "N3" to "N3",
    "N2" to "N2",
    "N1" to "N1"
)

internal val KANJI_LEVELS = listOf("N5", "N4", "N3", "N2", "N1")

@Composable
fun CoursesScreen(
    state: UiState,
    onStudyLesson: (Int) -> Unit,
    onOpenLessonVocab: (Int) -> Unit,
    modifier: Modifier = Modifier,
    initialSubTab: Int = 0,
    navNonce: Int = 0,
    onLoadKanjiByLevel: (level: String) -> Unit = {},
    onSubmitKanjiReview: (kanjiChar: String, rating: ReviewRating, strokeScore: Int, durationMs: Long) -> Unit = { _, _, _, _ -> },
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
    var subTab by rememberSaveable { mutableIntStateOf(initialSubTab.coerceIn(0, 4)) }
    var levelFilter by rememberSaveable { mutableStateOf("") }
    var kanjiLevelFilter by rememberSaveable {
        mutableStateOf(state.activeKanjiLevelFilter.takeIf { it in KANJI_LEVELS } ?: "N5")
    }
    var grammarQuery by rememberSaveable { mutableStateOf("") }
    var lastHandledNavNonce by rememberSaveable { mutableIntStateOf(0) }

    LaunchedEffect(navNonce) {
        if (navNonce > lastHandledNavNonce) {
            lastHandledNavNonce = navNonce
            subTab = initialSubTab.coerceIn(0, 4)
            if (subTab == 1) onLoadKanjiByLevel(kanjiLevelFilter)
            if (subTab == 2) onSearchGrammar(grammarQuery, levelFilter)
            if (subTab == 3) onLoadReadingPassages(levelFilter)
        }
    }

    val tabLabels = listOf("Từ vựng", "Kanji", "Ngữ pháp", "Đọc hiểu", "Kana")

    Column(
        modifier = modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            tabLabels.forEachIndexed { idx, label ->
                SegmentedButton(
                    selected = subTab == idx,
                    onClick = {
                        subTab = idx
                        if (idx == 1) onLoadKanjiByLevel(kanjiLevelFilter)
                        if (idx == 2) onSearchGrammar(grammarQuery, levelFilter)
                        if (idx == 3) onLoadReadingPassages(levelFilter)
                    },
                    shape = SegmentedButtonDefaults.itemShape(index = idx, count = tabLabels.size),
                    label = {
                        Text(
                            label,
                            fontSize = 10.5.sp,
                            maxLines = 1,
                            softWrap = false,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                )
            }
        }

        if (subTab == 4) {
            KanaCourseTab(
                hiragana = state.kanaHiragana,
                katakana = state.kanaKatakana,
                onSpeak = onSpeak
            )
            return@Column
        }

        if (subTab == 1) {
            KanjiCourseTab(
                entries = state.kanjiEntries,
                selectedLevel = kanjiLevelFilter,
                allLevelProgress = state.allLevelProgress,
                onSelectLevel = { lvl ->
                    kanjiLevelFilter = lvl
                    onLoadKanjiByLevel(lvl)
                },
                onSubmitReview = onSubmitKanjiReview,
                onOpenWordInDict = onOpenWordInDict,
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
                        if (subTab == 2) onSearchGrammar(grammarQuery, lvl)
                        if (subTab == 3) onLoadReadingPassages(lvl)
                    },
                    label = { Text(lbl, maxLines = 1, softWrap = false) }
                )
            }
        }

        when (subTab) {
            0 -> VocabCourseTab(
                lessons = state.lessons,
                levelFilter = levelFilter,
                onStudyLesson = onStudyLesson,
                onOpenLessonVocab = onOpenLessonVocab
            )
            2 -> GrammarCourseTab(
                entries = state.grammarEntries,
                masteredIds = state.masteredGrammarIds,
                dueCount = state.grammarDueCount,
                levelFilter = levelFilter,
                query = grammarQuery,
                onQueryChange = {
                    grammarQuery = it
                    onSearchGrammar(it, levelFilter)
                },
                onToggleMastered = onToggleGrammarMastered,
                onGenerateQuiz = onGenerateGrammarQuiz,
                onGetDueCards = onGetDueGrammarCards,
                onPreviewSchedule = onPreviewGrammarSchedule,
                onSubmitReview = onSubmitGrammarReview,
                onSpeak = onSpeak
            )
            3 -> ReadingCourseTab(
                passages = state.readingPassages,
                levelFilter = levelFilter,
                onGetReadingPassage = onGetReadingPassage,
                onSubmitReadingResult = onSubmitReadingResult,
                onOpenWordInDict = onOpenWordInDict,
                onSpeak = onSpeak
            )
        }
    }
}
