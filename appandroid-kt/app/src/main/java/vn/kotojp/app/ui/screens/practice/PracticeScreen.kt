package vn.kotojp.app.ui.screens.practice

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.kotojp_core.ReviewRating
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.state.UiState


internal val PRACTICE_MODES = listOf("Thẻ nhớ", "Trắc nghiệm", "Gõ", "Thi thử")
internal val PRACTICE_LEVEL_CHIPS = listOf(
    "Tất cả" to "",
    "N5" to "N5",
    "N4" to "N4",
    "N3" to "N3",
    "N2" to "N2",
    "N1" to "N1"
)
internal val QUIZ_MODES = listOf(
    "meaning" to "Chọn nghĩa",
    "reading" to "Cách đọc",
    "listening" to "Nghe hiểu",
    "fill_blank" to "Điền câu"
)
internal val OPTION_LETTERS = listOf("A", "B", "C", "D")

internal data class RatingBtnSpec(
    val rating: ReviewRating,
    val title: String,
    val interval: String,
    val bg: Color,
    val fg: Color,
    val border: Color
)


@Composable
fun PracticeScreen(
    state: UiState,
    vm: KotoJpViewModel,
    onBackHome: () -> Unit,
    modifier: Modifier = Modifier,
    initialMode: Int = 0,
    navNonce: Int = 0
) {
    var mode by rememberSaveable(initialMode, navNonce) { mutableIntStateOf(initialMode.coerceIn(0, 3)) }

    Column(
        modifier = modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp, vertical = 6.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            PRACTICE_MODES.forEachIndexed { idx, label ->
                SegmentedButton(
                    selected = mode == idx,
                    onClick = { mode = idx },
                    shape = SegmentedButtonDefaults.itemShape(index = idx, count = PRACTICE_MODES.size),
                    label = {
                        Text(label, fontSize = 11.5.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
                    }
                )
            }
        }

        when (mode) {
            1 -> QuizSubScreen(state, vm)
            2 -> TypingSubScreen(state, vm, onBackHome)
            3 -> MockExamSubScreen(state, vm)
            else -> FlashcardSubScreen(state, vm, navNonce, onBackHome)
        }
    }
}

