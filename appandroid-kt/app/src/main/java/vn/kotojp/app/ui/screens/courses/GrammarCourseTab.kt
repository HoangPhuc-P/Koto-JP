package vn.kotojp.app.ui.screens.courses

import android.os.SystemClock
import androidx.compose.foundation.BorderStroke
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
import uniffi.kotojp_core.GrammarEntry
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import vn.kotojp.app.R
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder

private val GRAMMAR_QUIZ_OPTION_LABELS = listOf("A", "B", "C", "D")

@Composable
internal fun GrammarCourseTab(
    entries: List<GrammarEntry>,
    masteredIds: Set<String>,
    dueCount: Int,
    levelFilter: String,
    query: String,
    onQueryChange: (String) -> Unit,
    onToggleMastered: (String) -> Unit,
    onGenerateQuiz: suspend (levelFilter: String, count: Int, mode: String) -> List<QuizQuestion>,
    onGetDueCards: suspend (levelFilter: String) -> List<GrammarCardEntry>,
    onPreviewSchedule: suspend (String) -> SchedulePreview?,
    onSubmitReview: (grammarId: String, rating: ReviewRating, durationMs: Long) -> Unit,
    onSpeak: (String) -> Unit
) {
    val kotoColors = LocalKotoColors.current
    var showGrammarQuiz by rememberSaveable { mutableStateOf(false) }
    var showGrammarSrs by rememberSaveable { mutableStateOf(false) }
    val masteredCount = remember(entries, masteredIds) { entries.count { it.id in masteredIds } }
    val gTotal = entries.size
    val gPct = if (gTotal > 0) masteredCount.toFloat() / gTotal.toFloat() else 0f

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
                    text = "Tiến độ ngữ pháp: $masteredCount/$gTotal mẫu đã thuộc",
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
                    .clip(RoundedCornerShape(999.dp)),
                color = kotoColors.accentText,
                trackColor = MaterialTheme.colorScheme.surfaceVariant
            )
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(
                    onClick = { showGrammarSrs = true },
                    modifier = Modifier.weight(1f).heightIn(min = 44.dp),
                    contentPadding = PaddingValues(horizontal = 8.dp),
                    shape = RoundedCornerShape(10.dp)
                ) {
                    Text(
                        text = "Ôn Ngữ pháp ($dueCount)",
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
                    Text("Trắc nghiệm", fontSize = 12.sp, fontWeight = FontWeight.Bold, maxLines = 1)
                }
            }
        }
    }

    OutlinedTextField(
        value = query,
        onValueChange = onQueryChange,
        placeholder = { Text("Tìm ngữ pháp: てから, mặc dù, bakari...", fontSize = 13.sp) },
        singleLine = true,
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(14.dp)
    )

    if (entries.isEmpty()) {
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
                items = entries,
                key = { it.id },
                contentType = { "grammar_card" }
            ) { g ->
                val isMastered = g.id in masteredIds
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
                                onClick = { onToggleMastered(g.id) },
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
                            Text(g.romaji, fontSize = 11.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        Text(g.meaningVi, fontWeight = FontWeight.SemiBold, color = kotoColors.accentText, fontSize = 14.sp)
                        Surface(shape = RoundedCornerShape(8.dp), color = MaterialTheme.colorScheme.surfaceVariant) {
                            Text(
                                text = "Cấu trúc: ${g.formation}",
                                fontSize = 12.sp,
                                modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp)
                            )
                        }
                        Text(g.explanationVi, fontSize = 12.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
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
            onGenerate = onGenerateQuiz,
            onDismiss = { showGrammarQuiz = false }
        )
    }
    if (showGrammarSrs) {
        GrammarSrsReviewSheet(
            levelFilter = levelFilter,
            onLoadDue = onGetDueCards,
            onPreview = onPreviewSchedule,
            onSubmitReview = onSubmitReview,
            onSpeak = onSpeak,
            onDismiss = { showGrammarSrs = false }
        )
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
                                        GRAMMAR_QUIZ_OPTION_LABELS.getOrElse(oIdx) { "${oIdx + 1}" },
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
