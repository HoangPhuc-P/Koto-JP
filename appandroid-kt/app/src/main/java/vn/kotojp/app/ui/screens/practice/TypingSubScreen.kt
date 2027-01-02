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
internal fun TypingSubScreen(
    state: UiState,
    vm: KotoJpViewModel,
    onBackHome: () -> Unit
) {
    val cards = state.dueCards
    var idx by remember(state.dueSessionId) { mutableIntStateOf(0) }
    var rawInput by remember(state.dueSessionId) { mutableStateOf("") }
    var submitted by remember(state.dueSessionId) { mutableStateOf(false) }
    var isCorrect by remember(state.dueSessionId) { mutableStateOf(false) }
    var total by remember(state.dueSessionId) { mutableIntStateOf(0) }
    var correct by remember(state.dueSessionId) { mutableIntStateOf(0) }
    var shownAt by remember(state.dueSessionId) { mutableLongStateOf(SystemClock.elapsedRealtime()) }
    var personalNote by remember { mutableStateOf("") }
    val kotoColors = LocalKotoColors.current

    if (cards.isEmpty() || idx >= cards.size) {
        Column(modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                PRACTICE_LEVEL_CHIPS.forEach { (lbl, lvl) ->
                    FilterChip(
                        selected = state.activeLessonFilter <= 0 && state.activePracticeLevelFilter == lvl,
                        onClick = { vm.setPracticeLevelFilter(lvl) },
                        label = { Text(lbl, fontSize = 11.5.sp, maxLines = 1, softWrap = false) }
                    )
                }
            }
            Box(modifier = Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                Card(
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                    border = kotoCardBorder(),
                    shape = RoundedCornerShape(20.dp),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(
                        modifier = Modifier.padding(24.dp).fillMaxWidth(),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Text("Hoàn thành luyện gõ!", fontSize = 18.sp, fontWeight = FontWeight.Bold)
                        Text("Kết quả: $correct / $total thẻ đúng", fontSize = 14.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = onBackHome, modifier = Modifier.weight(1f)) { Text("Về Hôm nay") }
                            Button(onClick = { vm.loadDueCards(-1, state.activePracticeLevelFilter) }, modifier = Modifier.weight(1f)) { Text("Tải thêm") }
                        }
                    }
                }
            }
        }
        return
    }

    val card = cards[idx]
    val kanaPreview = remember(rawInput) { vm.convertRomajiToKana(rawInput) }
    LaunchedEffect(card.id) {
        personalNote = ""
        shownAt = SystemClock.elapsedRealtime()
        personalNote = vm.getUserNote(card.id)
    }

    Column(
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            PRACTICE_LEVEL_CHIPS.forEach { (lbl, lvl) ->
                FilterChip(
                    selected = state.activeLessonFilter <= 0 && state.activePracticeLevelFilter == lvl,
                    onClick = { vm.setPracticeLevelFilter(lvl) },
                    label = { Text(lbl, fontSize = 11.5.sp, maxLines = 1, softWrap = false) }
                )
            }
        }
        LinearProgressIndicator(
            progress = { idx.toFloat() / cards.size.coerceAtLeast(1).toFloat() },
            modifier = Modifier.fillMaxWidth().height(6.dp).clip(RoundedCornerShape(999.dp)),
            color = LocalKotoColors.current.accentText,
            trackColor = MaterialTheme.colorScheme.surfaceVariant
        )
        Card(
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
            border = kotoCardBorder(),
            shape = RoundedCornerShape(20.dp),
            modifier = Modifier.fillMaxWidth()
        ) {
            Column(
                modifier = Modifier.padding(20.dp).fillMaxWidth(),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Text("${idx + 1}/${cards.size} · ${if (card.lesson == 0) "Từ của tôi" else "Bài ${card.lesson}"}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Text(card.kanji, fontSize = 38.sp, fontWeight = FontWeight.ExtraBold, textAlign = TextAlign.Center)
                Text(card.meaning, fontSize = 15.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)

                androidx.compose.material3.OutlinedTextField(
                    value = rawInput,
                    onValueChange = { if (!submitted) rawInput = it },
                    placeholder = { Text("Gõ Romaji (vd: senkyo → せんきょ)") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )
                Text(
                    text = if (kanaPreview.isBlank()) "Tự động chuyển sang Hiragana khi gõ" else "Hiragana: $kanaPreview",
                    fontSize = 14.sp,
                    fontWeight = FontWeight.Bold,
                    color = kotoColors.accentText
                )

                if (submitted) {
                    Surface(
                        color = if (isCorrect) kotoColors.goodBg else kotoColors.againBg,
                        shape = RoundedCornerShape(12.dp),
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(
                                text = if (isCorrect) "Chính xác! ${card.hiragana} (${card.romaji})"
                                else "Chưa đúng — Đáp án: ${card.hiragana} (${card.romaji})",
                                fontSize = 13.5.sp,
                                fontWeight = FontWeight.Bold,
                                color = if (isCorrect) kotoColors.goodFg else kotoColors.againFg
                            )
                            val tip = personalNote.ifBlank { card.note }
                            if (tip.isNotBlank()) {
                                Text("Ghi chú: $tip", fontSize = 12.sp, color = if (isCorrect) kotoColors.goodFg else kotoColors.againFg)
                            }
                        }
                    }
                    Button(
                        onClick = {
                            idx += 1
                            rawInput = ""
                            submitted = false
                            isCorrect = false
                        },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                    ) { Text("Thẻ tiếp theo") }
                } else {
                    Button(
                        onClick = {
                            val ok = uniffi.kotojp_core.checkTypingAnswer(
                                userInput = kanaPreview.trim().ifBlank { rawInput.trim() },
                                expectedKanji = card.kanji,
                                expectedHiragana = card.hiragana
                            ) || uniffi.kotojp_core.checkTypingAnswer(
                                userInput = rawInput.trim(),
                                expectedKanji = card.kanji,
                                expectedHiragana = card.hiragana
                            )
                            if (rawInput.isNotBlank()) {
                                submitted = true
                                isCorrect = ok
                                total += 1
                                if (ok) correct += 1
                                val elapsed = (SystemClock.elapsedRealtime() - shownAt).coerceIn(0L, 120_000L)
                                vm.submitQuizAnswer(card.id, ok, elapsed)
                                vm.speak(card.hiragana.ifBlank { card.kanji })
                            }
                        },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)
                    ) { Text("Kiểm tra đáp án") }
                }
            }
        }
    }
}
