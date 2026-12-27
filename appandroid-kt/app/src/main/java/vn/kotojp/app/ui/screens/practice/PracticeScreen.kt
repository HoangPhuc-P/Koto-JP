package vn.kotojp.app.ui.screens.practice

import android.os.SystemClock
import androidx.compose.animation.core.animateFloatAsState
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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.state.UiState
import vn.kotojp.app.ui.components.LessonPickerSheet
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder
import java.util.Locale


internal val PRACTICE_MODES = listOf("Thẻ ghi nhớ", "Trắc nghiệm", "Gõ đáp án")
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
    var mode by rememberSaveable(initialMode, navNonce) { mutableIntStateOf(initialMode.coerceIn(0, 2)) }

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
                    icon = {
                        Icon(
                            painterResource(
                                when (idx) {
                                    0 -> R.drawable.ic_ui_layers
                                    1 -> R.drawable.ic_ui_quiz
                                    else -> R.drawable.ic_ui_keyboard
                                }
                            ),
                            contentDescription = null,
                            modifier = Modifier.size(16.dp)
                        )
                    },
                    label = {
                        Text(label, fontSize = 12.5.sp, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
                    }
                )
            }
        }

        when (mode) {
            1 -> QuizSubScreen(state, vm)
            2 -> TypingSubScreen(state, vm, onBackHome)
            else -> FlashcardSubScreen(state, vm, navNonce, onBackHome)
        }
    }
}

