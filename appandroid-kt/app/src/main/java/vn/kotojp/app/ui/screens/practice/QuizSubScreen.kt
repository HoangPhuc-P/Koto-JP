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


@Composable
internal fun QuizSubScreen(state: UiState, vm: KotoJpViewModel) {
    var mode by rememberSaveable { mutableStateOf("meaning") }
    var lessonFilter by rememberSaveable { mutableIntStateOf(-1) }
    var levelFilter by rememberSaveable { mutableStateOf(state.activePracticeLevelFilter) }
    var showLessonPicker by remember { mutableStateOf(false) }
    var loading by remember { mutableStateOf(true) }
    var questions by remember { mutableStateOf<List<QuizQuestion>>(emptyList()) }
    var idx by remember { mutableIntStateOf(0) }
    var score by remember { mutableIntStateOf(0) }
    var selectedIdx by remember { mutableIntStateOf(-1) }
    var slowAudio by rememberSaveable { mutableStateOf(false) }
    var hideListeningText by rememberSaveable { mutableStateOf(true) }
    var questionShownAt by remember { mutableLongStateOf(SystemClock.elapsedRealtime()) }
    var reloadNonce by remember { mutableIntStateOf(0) }
    val kotoColors = LocalKotoColors.current

    LaunchedEffect(mode, lessonFilter, levelFilter, reloadNonce) {
        loading = true
        try {
            val loaded = vm.generateQuiz(lessonFilter, mode, 10, jlptLevel = levelFilter)
            questions = loaded
            idx = 0
            score = 0
            selectedIdx = -1
            questionShownAt = SystemClock.elapsedRealtime()
            if (mode == "listening" && loaded.isNotEmpty()) {
                hideListeningText = true
                vm.speakWithRate(loaded[0].prompt, if (slowAudio) 0.75f else 1.0f)
            }
        } finally {
            loading = false
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            PRACTICE_LEVEL_CHIPS.forEach { (lbl, lvl) ->
                FilterChip(
                    selected = lessonFilter <= 0 && levelFilter == lvl,
                    onClick = {
                        levelFilter = lvl
                        lessonFilter = -1
                    },
                    label = { Text(lbl, fontSize = 11.5.sp, maxLines = 1, softWrap = false) }
                )
            }
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            FilterChip(
                selected = lessonFilter != -1,
                onClick = { showLessonPicker = true },
                label = { Text(if (lessonFilter == -1) "Tất cả bài học" else "Bài $lessonFilter", maxLines = 1, softWrap = false) },
                trailingIcon = {
                    Icon(
                        painterResource(R.drawable.ic_ui_chevron_down),
                        contentDescription = null,
                        modifier = Modifier.size(15.dp)
                    )
                }
            )
            QUIZ_MODES.forEach { (m, l) ->
                FilterChip(selected = mode == m, onClick = { mode = m }, label = { Text(l, maxLines = 1, softWrap = false) })
            }
        }

        if (loading) {
            Box(
                modifier = Modifier.fillMaxWidth().padding(vertical = 48.dp),
                contentAlignment = Alignment.Center
            ) {
                CircularProgressIndicator()
            }
            return@Column
        }

        val q = questions.getOrNull(idx)
        if (q == null) {
            Card(
                modifier = Modifier.fillMaxWidth(),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(18.dp)
            ) {
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    modifier = Modifier.fillMaxWidth().padding(24.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    if (questions.isEmpty()) {
                        Text("Chưa đủ câu hỏi cho chế độ này", fontSize = 16.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center)
                        Text("Hãy thử đổi sang bài học khác hoặc chọn 'Tất cả bài'.", fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)
                    } else {
                        val pct = (score * 100) / questions.size.coerceAtLeast(1)
                        Text("Hoàn thành Trắc nghiệm!", fontSize = 18.sp, fontWeight = FontWeight.Bold)
                        Text(
                            String.format(Locale.US, "Kết quả: %d / %d (%d%%)", score, questions.size, pct),
                            fontSize = 22.sp,
                            fontWeight = FontWeight.ExtraBold,
                            color = kotoColors.accentText
                        )
                    }
                    Button(
                        onClick = { reloadNonce += 1 },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                        shape = RoundedCornerShape(12.dp)
                    ) { Text("Làm bộ mới") }
                }
            }
        } else {
            val answered = selectedIdx != -1
            val isLast = idx + 1 == questions.size
            LinearProgressIndicator(
                progress = { idx.toFloat() / questions.size.coerceAtLeast(1).toFloat() },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(6.dp)
                    .clip(RoundedCornerShape(999.dp)),
                color = kotoColors.accentText,
                trackColor = MaterialTheme.colorScheme.surfaceVariant
            )
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(18.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text("Câu ${idx + 1}/${questions.size}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Text("Điểm: $score", fontSize = 12.sp, fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                    }

                    if (mode == "listening") {
                        Text("Nghe phát âm và chọn nghĩa đúng:", fontSize = 16.sp, fontWeight = FontWeight.Bold)
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            Button(
                                onClick = { vm.speakWithRate(q.prompt, if (slowAudio) 0.75f else 1.0f) },
                                modifier = Modifier.heightIn(min = 46.dp),
                                shape = RoundedCornerShape(12.dp)
                            ) {
                                Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(18.dp))
                                Spacer(Modifier.width(6.dp))
                                Text("Nghe lại")
                            }
                            FilterChip(
                                selected = slowAudio,
                                onClick = {
                                    slowAudio = !slowAudio
                                    vm.speakWithRate(q.prompt, if (slowAudio) 0.75f else 1.0f)
                                },
                                label = { Text(if (slowAudio) "0.75x" else "1.0x", maxLines = 1, softWrap = false) }
                            )
                            FilterChip(
                                selected = !hideListeningText || answered,
                                enabled = !answered,
                                onClick = { hideListeningText = !hideListeningText },
                                label = {
                                    Text(
                                        if (answered) "Đã hiện chữ" else if (hideListeningText) "Hiện chữ" else "Ẩn chữ",
                                        maxLines = 1,
                                        softWrap = false
                                    )
                                }
                            )
                        }
                        if (!hideListeningText || answered) {
                            Surface(
                                shape = RoundedCornerShape(10.dp),
                                color = MaterialTheme.colorScheme.surfaceVariant,
                                modifier = Modifier.fillMaxWidth()
                            ) {
                                Column(modifier = Modifier.padding(10.dp)) {
                                    Text(q.prompt, fontSize = 20.sp, fontWeight = FontWeight.Bold)
                                    if (q.subPrompt.isNotBlank()) {
                                        Text(q.subPrompt, fontSize = 12.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                }
                            }
                        }
                    } else {
                        Text(q.prompt, fontSize = 23.sp, fontWeight = FontWeight.Bold, lineHeight = 30.sp)
                        if (q.subPrompt.isNotBlank()) {
                            Text(q.subPrompt, fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }

                    q.options.forEachIndexed { oIdx, opt ->
                        val isCorrect = oIdx == q.correctIndex
                        val isChosen = oIdx == selectedIdx
                        val borderColor = when {
                            !answered -> kotoColors.borderStrong
                            isCorrect -> kotoColors.goodColor
                            isChosen -> kotoColors.againColor
                            else -> MaterialTheme.colorScheme.outlineVariant
                        }
                        val bgColor = when {
                            !answered -> MaterialTheme.colorScheme.surfaceVariant
                            isCorrect -> kotoColors.goodBg
                            isChosen -> kotoColors.againBg
                            else -> Color.Transparent
                        }
                        val fgText = when {
                            !answered -> MaterialTheme.colorScheme.onSurface
                            isCorrect -> kotoColors.goodFg
                            isChosen -> kotoColors.againFg
                            else -> MaterialTheme.colorScheme.onSurfaceVariant
                        }
                        OutlinedButton(
                            onClick = {
                                if (!answered) {
                                    selectedIdx = oIdx
                                    if (isCorrect) score += 1
                                    val elapsed = (SystemClock.elapsedRealtime() - questionShownAt).coerceIn(0L, 120_000L)
                                    vm.submitQuizAnswer(q.vocabId, isCorrect, elapsed)
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 10.dp),
                            shape = RoundedCornerShape(12.dp),
                            border = BorderStroke(if (answered && (isCorrect || isChosen)) 2.dp else 1.dp, borderColor),
                            colors = ButtonDefaults.outlinedButtonColors(containerColor = bgColor)
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(6.dp),
                                    color = MaterialTheme.colorScheme.surface
                                ) {
                                    Text(
                                        text = OPTION_LETTERS.getOrElse(oIdx) { "${oIdx + 1}" },
                                        fontSize = 11.sp,
                                        fontWeight = FontWeight.Bold,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        modifier = Modifier.padding(horizontal = 7.dp, vertical = 3.dp)
                                    )
                                }
                                Text(
                                    text = opt,
                                    modifier = Modifier.weight(1f),
                                    textAlign = TextAlign.Start,
                                    fontWeight = FontWeight.SemiBold,
                                    color = fgText
                                )
                            }
                        }
                    }

                    if (answered) {
                        val ok = selectedIdx == q.correctIndex
                        Surface(
                            shape = RoundedCornerShape(12.dp),
                            color = if (ok) kotoColors.goodBg else kotoColors.againBg,
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Text(
                                text = if (ok) "Chính xác!" else "Chưa đúng — Đáp án đúng: ${q.correctAnswer}",
                                fontSize = 13.5.sp,
                                fontWeight = FontWeight.Bold,
                                color = if (ok) kotoColors.goodFg else kotoColors.againFg,
                                modifier = Modifier.padding(12.dp)
                            )
                        }
                        Button(
                            onClick = {
                                val nextIdx = idx + 1
                                idx = nextIdx
                                selectedIdx = -1
                                questionShownAt = SystemClock.elapsedRealtime()
                                if (mode == "listening") {
                                    hideListeningText = true
                                    questions.getOrNull(nextIdx)?.let {
                                        vm.speakWithRate(it.prompt, if (slowAudio) 0.75f else 1.0f)
                                    }
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Text(if (isLast) "Xem kết quả" else "Câu tiếp theo")
                        }
                    }
                }
            }
        }
    }

    if (showLessonPicker) {
        LessonPickerSheet(
            lessons = state.lessons,
            selectedLesson = lessonFilter,
            onSelect = { lessonFilter = it },
            onDismiss = { showLessonPicker = false }
        )
    }
}

