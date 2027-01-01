package vn.kotojp.app.ui.screens.courses

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.CancellationException
import uniffi.kotojp_core.ReadingPassageDetail
import uniffi.kotojp_core.ReadingPassageSummary
import vn.kotojp.app.R
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder

private val FURIGANA_TOKEN_RE = Regex("""([^\s\[\]]+)\[([^\[\]]+)\]""")

private fun formatInlineFurigana(text: String, showFurigana: Boolean): String {
    if (showFurigana) {
        return FURIGANA_TOKEN_RE.replace(text) { m -> "${m.groupValues[1]} (${m.groupValues[2]})" }
    }
    return FURIGANA_TOKEN_RE.replace(text) { m -> m.groupValues[1] }
}

@Composable
internal fun ReadingCourseTab(
    passages: List<ReadingPassageSummary>,
    levelFilter: String,
    onGetReadingPassage: suspend (String) -> ReadingPassageDetail?,
    onSubmitReadingResult: (readingId: String, score: Int, total: Int) -> Unit,
    onOpenWordInDict: (String) -> Unit,
    onSpeak: (String) -> Unit
) {
    val kotoColors = LocalKotoColors.current
    var selectedReadingId by rememberSaveable { mutableStateOf<String?>(null) }
    val filteredReadings = remember(passages, levelFilter) {
        if (levelFilter.isEmpty()) passages
        else passages.filter { it.level == levelFilter }
    }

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
                                        onClick = { if (!submitted) answers = answers + (qIdx to oIdx) },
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
