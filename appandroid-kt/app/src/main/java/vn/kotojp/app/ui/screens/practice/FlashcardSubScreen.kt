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
internal fun FlashcardSubScreen(
    state: UiState,
    vm: KotoJpViewModel,
    navNonce: Int,
    onBackHome: () -> Unit
) {
    val cards = state.dueCards
    val session = state.flashcardSession
    val idx = session.index
    val flipped = session.flipped
    val sessionTotal = session.sessionTotal
    val sessionCorrect = session.sessionCorrect
    var preview by remember { mutableStateOf<SchedulePreview?>(null) }
    var cardShownAt by remember(state.dueSessionId, navNonce, idx) { mutableLongStateOf(SystemClock.elapsedRealtime()) }
    var showLessonPicker by remember { mutableStateOf(false) }
    val haptic = LocalHapticFeedback.current
    val kotoColors = LocalKotoColors.current

    if (cards.isEmpty() || idx >= cards.size) {
        val summaryText = if (sessionTotal > 0) {
            val pct = (sessionCorrect * 100) / sessionTotal
            "Bạn vừa ôn $sessionTotal thẻ · Nhớ tốt $sessionCorrect/$sessionTotal ($pct%)"
        } else {
            "Bạn đã hoàn thành toàn bộ thẻ đến hạn trong hàng đợi này."
        }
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
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                        modifier = Modifier.padding(24.dp).fillMaxWidth()
                    ) {
                        Surface(
                            shape = RoundedCornerShape(999.dp),
                            color = kotoColors.goodBg
                        ) {
                            Text(
                                "Hoàn thành phiên học!",
                                fontSize = 12.sp,
                                fontWeight = FontWeight.Bold,
                                color = kotoColors.goodFg,
                                modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp)
                            )
                        }
                        Text(
                            "Tuyệt vời! Đã ôn hết hàng đợi",
                            fontWeight = FontWeight.Bold,
                            fontSize = 18.sp,
                            textAlign = TextAlign.Center
                        )
                        Text(
                            summaryText,
                            fontSize = 13.5.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            textAlign = TextAlign.Center
                        )
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            OutlinedButton(
                                onClick = onBackHome,
                                modifier = Modifier.weight(1f).heightIn(min = 48.dp)
                            ) {
                                Text("Về Hôm nay", maxLines = 1, softWrap = false)
                            }
                            Button(
                                onClick = { vm.restartFlashcardSession() },
                                modifier = Modifier.weight(1f).heightIn(min = 48.dp)
                            ) {
                                Text(
                                    if (state.activeLessonFilter > 0) "Ôn lại bài" else "Tải thêm",
                                    maxLines = 1,
                                    softWrap = false
                                )
                            }
                        }
                        if (state.canUndoReview && idx > 0) {
                            OutlinedButton(
                                onClick = { vm.undoFlashcardReview(SystemClock.elapsedRealtime()) },
                                modifier = Modifier.fillMaxWidth().heightIn(min = 44.dp)
                            ) {
                                Icon(painterResource(R.drawable.ic_ui_undo), contentDescription = null, modifier = Modifier.size(16.dp))
                                Spacer(Modifier.width(6.dp))
                                Text("Hoàn tác thẻ vừa chấm", maxLines = 1, softWrap = false)
                            }
                        }
                    }
                }
            }
        }
        return
    }

    val card = cards[idx]
    LaunchedEffect(card.id) {
        preview = null
        cardShownAt = SystemClock.elapsedRealtime()
        preview = vm.previewSchedule(card.id)
    }

    val flipAnim = animateFloatAsState(targetValue = if (flipped) 180f else 0f, label = "fcFlip")
    val showBack by remember { derivedStateOf { flipAnim.value > 90f } }
    val progressFrac = idx.toFloat() / cards.size.coerceAtLeast(1).toFloat()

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
        LinearProgressIndicator(
            progress = { progressFrac },
            modifier = Modifier
                .fillMaxWidth()
                .height(6.dp)
                .clip(RoundedCornerShape(999.dp)),
            color = kotoColors.accentText,
            trackColor = MaterialTheme.colorScheme.surfaceVariant
        )
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            FilterChip(
                selected = state.activeLessonFilter > 0,
                onClick = { showLessonPicker = true },
                label = {
                    Text(
                        "${idx + 1}/${cards.size} · " + if (state.activeLessonFilter > 0) "Bài ${state.activeLessonFilter}" else "Bài ${card.lesson}",
                        fontSize = 12.sp,
                        maxLines = 1,
                        softWrap = false
                    )
                },
                trailingIcon = {
                    Icon(
                        painterResource(R.drawable.ic_ui_chevron_down),
                        contentDescription = null,
                        modifier = Modifier.size(15.dp)
                    )
                }
            )
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                if (state.canUndoReview && idx > 0) {
                    OutlinedButton(
                        onClick = { vm.undoFlashcardReview(SystemClock.elapsedRealtime()) },
                        modifier = Modifier.heightIn(min = 40.dp),
                        contentPadding = PaddingValues(horizontal = 10.dp)
                    ) {
                        Icon(painterResource(R.drawable.ic_ui_undo), contentDescription = "Hoàn tác", modifier = Modifier.size(16.dp))
                    }
                }
                OutlinedButton(
                    onClick = { vm.shuffleRemainingDueCards(idx) },
                    modifier = Modifier.heightIn(min = 40.dp),
                    contentPadding = PaddingValues(horizontal = 10.dp)
                ) {
                    Icon(painterResource(R.drawable.ic_ui_shuffle), contentDescription = "Trộn thẻ", modifier = Modifier.size(16.dp))
                }
                OutlinedButton(
                    onClick = { vm.speak(card.hiragana.ifBlank { card.kanji }) },
                    modifier = Modifier.heightIn(min = 40.dp),
                    contentPadding = PaddingValues(horizontal = 10.dp)
                ) {
                    Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = "Nghe", modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(4.dp))
                    Text("Nghe", fontSize = 12.5.sp, maxLines = 1, softWrap = false)
                }
            }
        }

        // Flip card reading animation strictly in graphicsLayer + derivedStateOf
        Card(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f)
                .heightIn(min = 190.dp)
                .graphicsLayer {
                    rotationY = flipAnim.value
                    cameraDistance = 12f * density
                }
                .semantics {
                    contentDescription = if (showBack) "Mặt sau thẻ ghi nhớ: ${card.meaning}" else "Mặt trước thẻ ghi nhớ: ${card.kanji}. Chạm để lật đáp án."
                }
                .clickable(role = Role.Button) {
                    vm.flipFlashcard(SystemClock.elapsedRealtime())
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                },
            shape = RoundedCornerShape(22.dp),
            border = if (flipped) BorderStroke(1.5.dp, LocalKotoColors.current.accentText) else kotoCardBorder(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface)
        ) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(20.dp),
                contentAlignment = Alignment.Center
            ) {
                if (!showBack) {
                    val frontFontSp = when {
                        card.kanji.length <= 4 -> 44.sp
                        card.kanji.length <= 8 -> 32.sp
                        else -> 24.sp
                    }
                    Column(
                        modifier = Modifier.verticalScroll(rememberScrollState()),
                        horizontalAlignment = Alignment.CenterHorizontally
                    ) {
                        if (card.wordType.isNotBlank()) {
                            Surface(
                                shape = RoundedCornerShape(999.dp),
                                color = MaterialTheme.colorScheme.primaryContainer
                            ) {
                                Text(
                                    "${card.wordType} · ${card.level}",
                                    fontSize = 11.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    color = MaterialTheme.colorScheme.onPrimaryContainer,
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp)
                                )
                            }
                            Spacer(Modifier.height(12.dp))
                        }
                        Text(
                            card.kanji,
                            fontSize = frontFontSp,
                            lineHeight = (frontFontSp.value * 1.2f).sp,
                            fontWeight = FontWeight.ExtraBold,
                            textAlign = TextAlign.Center
                        )
                        Spacer(Modifier.height(16.dp))
                        Text(
                            "Chạm vào thẻ để xem đáp án",
                            fontSize = 12.5.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                } else {
                    val subParts = buildList {
                        if (state.showRomaji && card.romaji.isNotBlank()) add(card.romaji)
                        if (card.hanviet.isNotBlank()) add(card.hanviet)
                    }
                    Column(
                        modifier = Modifier
                            .graphicsLayer { rotationY = 180f }
                            .verticalScroll(rememberScrollState()),
                        horizontalAlignment = Alignment.CenterHorizontally
                    ) {
                        Text(
                            card.hiragana,
                            fontSize = 26.sp,
                            fontWeight = FontWeight.Bold,
                            color = kotoColors.accentText,
                            textAlign = TextAlign.Center
                        )
                        if (subParts.isNotEmpty()) {
                            Text(
                                subParts.joinToString(" · "),
                                fontSize = 13.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                textAlign = TextAlign.Center
                            )
                        }
                        Spacer(Modifier.height(10.dp))
                        Text(
                            card.meaning,
                            fontSize = 20.sp,
                            fontWeight = FontWeight.Bold,
                            textAlign = TextAlign.Center
                        )
                        if (card.exampleJp.isNotBlank()) {
                            Spacer(Modifier.height(12.dp))
                            Text(
                                card.exampleJp,
                                fontSize = 14.sp,
                                fontWeight = FontWeight.SemiBold,
                                textAlign = TextAlign.Center
                            )
                            if (card.exampleVi.isNotBlank()) {
                                Spacer(Modifier.height(4.dp))
                                Text(
                                    card.exampleVi,
                                    fontSize = 12.5.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    textAlign = TextAlign.Center
                                )
                            }
                        }
                        Spacer(Modifier.height(12.dp))
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            if (card.exampleJp.isNotBlank()) {
                                OutlinedButton(
                                    onClick = { vm.speak(card.exampleJp) },
                                    modifier = Modifier.heightIn(min = 40.dp),
                                    contentPadding = PaddingValues(horizontal = 10.dp)
                                ) {
                                    Text("Đọc ví dụ", fontSize = 12.sp, maxLines = 1, softWrap = false)
                                }
                            }
                            OutlinedButton(
                                onClick = { vm.toggleFavorite(card.id) },
                                modifier = Modifier.heightIn(min = 40.dp),
                                contentPadding = PaddingValues(horizontal = 10.dp)
                            ) {
                                Icon(
                                    painterResource(if (card.isFavorite) R.drawable.ic_ui_star_filled else R.drawable.ic_ui_star),
                                    contentDescription = null,
                                    modifier = Modifier.size(14.dp)
                                )
                                Spacer(Modifier.width(4.dp))
                                Text(
                                    if (card.isFavorite) "Đã thích" else "Thích",
                                    fontSize = 12.sp,
                                    maxLines = 1,
                                    softWrap = false
                                )
                            }
                        }
                    }
                }
            }
        }

        if (!flipped) {
            Button(
                onClick = {
                    vm.flipFlashcard(SystemClock.elapsedRealtime())
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                },
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 50.dp),
                shape = RoundedCornerShape(14.dp)
            ) {
                Text("Hiện đáp án", fontWeight = FontWeight.Bold, fontSize = 15.sp)
            }
        } else {
            val p = preview
            val buttons = remember(p, kotoColors) {
                listOf(
                    RatingBtnSpec(ReviewRating.AGAIN, "Quên rồi", p?.againLabel ?: "1 phút", kotoColors.againBg, kotoColors.againFg, kotoColors.againColor),
                    RatingBtnSpec(ReviewRating.HARD, "Hơi khó", p?.hardLabel ?: "10 phút", kotoColors.hardBg, kotoColors.hardFg, kotoColors.hardColor),
                    RatingBtnSpec(ReviewRating.GOOD, "Nhớ tốt", p?.goodLabel ?: "1 ngày", kotoColors.goodBg, kotoColors.goodFg, kotoColors.goodColor),
                    RatingBtnSpec(ReviewRating.EASY, "Quá dễ", p?.easyLabel ?: "4 ngày", kotoColors.easyBg, kotoColors.easyFg, kotoColors.easyColor)
                )
            }
            // Responsive 2x2 grid prevents cramped text clipping on narrow phones!
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                buttons.chunked(2).forEach { pair ->
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        pair.forEach { spec ->
                            OutlinedButton(
                                onClick = {
                                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                    val now = SystemClock.elapsedRealtime()
                                    val elapsed = (now - cardShownAt).coerceIn(0L, 120_000L)
                                    vm.rateCurrentFlashcard(spec.rating, elapsed, now)
                                },
                                modifier = Modifier
                                    .weight(1f)
                                    .heightIn(min = 54.dp),
                                contentPadding = PaddingValues(horizontal = 8.dp, vertical = 6.dp),
                                border = BorderStroke(1.5.dp, spec.border),
                                colors = ButtonDefaults.outlinedButtonColors(containerColor = spec.bg, contentColor = spec.fg),
                                shape = RoundedCornerShape(12.dp)
                            ) {
                                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                                    Text(spec.title, fontSize = 13.5.sp, fontWeight = FontWeight.Bold, color = spec.fg, maxLines = 1, softWrap = false)
                                    Text(spec.interval, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = spec.fg, maxLines = 1, softWrap = false)
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if (showLessonPicker) {
        LessonPickerSheet(
            lessons = state.lessons,
            selectedLesson = state.activeLessonFilter,
            onSelect = { lesson ->
                if (lesson > 0) vm.loadLessonPracticeCards(lesson) else vm.loadDueCards(-1, state.activePracticeLevelFilter)
            },
            onDismiss = { showLessonPicker = false }
        )
    }
}

