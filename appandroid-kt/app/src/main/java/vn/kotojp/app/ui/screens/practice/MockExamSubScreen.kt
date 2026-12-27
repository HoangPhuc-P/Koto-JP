package vn.kotojp.app.ui.screens.practice

import androidx.compose.foundation.BorderStroke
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
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import uniffi.kotojp_core.ExamResult
import uniffi.kotojp_core.ExamSession
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.R
import vn.kotojp.app.state.UiState
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder
import java.util.Locale

private val MOCK_LEVELS = listOf("N5", "N4", "N3", "N2", "N1")
private val MOCK_PRESETS = listOf("quick" to "Nhanh 15p (20 câu)", "full" to "Chuẩn 35p (40 câu)")

private fun sectionLabelVi(section: String): String = when (section.lowercase(Locale.ROOT)) {
    "moji_goi" -> "Chữ Hán & Từ vựng"
    "bunpou" -> "Ngữ pháp"
    "dokkai" -> "Đọc hiểu"
    "choukai" -> "Nghe hiểu"
    else -> section
}

private fun formatCountdown(seconds: Int): String {
    val safe = seconds.coerceAtLeast(0)
    return String.format(Locale.US, "%02d:%02d", safe / 60, safe % 60)
}

@Composable
internal fun MockExamSubScreen(
    state: UiState,
    vm: KotoJpViewModel
) {
    val defaultLevel = state.targetJlptLevel.takeIf { it in MOCK_LEVELS } ?: "N5"
    var selectedLevel by rememberSaveable { mutableStateOf(defaultLevel) }
    var selectedPreset by rememberSaveable { mutableStateOf("quick") }
    var loading by remember { mutableStateOf(false) }
    var session by remember { mutableStateOf<ExamSession?>(null) }
    var answers by remember { mutableStateOf<List<Int>>(emptyList()) }
    var currentIdx by remember { mutableIntStateOf(0) }
    var remainingSecs by remember { mutableIntStateOf(0) }
    var result by remember { mutableStateOf<ExamResult?>(null) }
    var addedWrongToSrs by remember { mutableStateOf(false) }
    var slowRate by rememberSaveable { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    val kotoColors = LocalKotoColors.current

    val finishExam: () -> Unit = {
        val active = session
        if (active != null && result == null) {
            scope.launch {
                result = vm.evaluateJlptMockExam(active.level, active.questions, answers)
            }
        }
    }

    LaunchedEffect(session, result) {
        if (session == null || result != null) return@LaunchedEffect
        while (remainingSecs > 0 && result == null) {
            delay(1_000L)
            remainingSecs -= 1
        }
        if (remainingSecs <= 0 && result == null) {
            finishExam()
        }
    }

    val activeSession = session
    val activeResult = result

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        when {
            loading -> {
                Box(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 48.dp),
                    contentAlignment = Alignment.Center
                ) {
                    CircularProgressIndicator()
                }
            }

            activeResult != null -> {
                Card(
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                    border = BorderStroke(
                        1.5.dp,
                        if (activeResult.passed) kotoColors.goodColor else kotoColors.againColor
                    ),
                    shape = RoundedCornerShape(20.dp),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(
                        modifier = Modifier.padding(20.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                "Kết quả Thi thử ${activeResult.level}",
                                fontSize = 18.sp,
                                fontWeight = FontWeight.ExtraBold
                            )
                            Surface(
                                shape = RoundedCornerShape(999.dp),
                                color = if (activeResult.passed) kotoColors.goodBg else kotoColors.againBg
                            ) {
                                Text(
                                    text = if (activeResult.passed) "ĐẠT" else "CHƯA ĐẠT",
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Bold,
                                    color = if (activeResult.passed) kotoColors.goodFg else kotoColors.againFg,
                                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp)
                                )
                            }
                        }
                        Text(
                            text = "${activeResult.score100}/100 điểm (${activeResult.totalCorrect}/${activeResult.totalQuestions} câu đúng)",
                            fontSize = 22.sp,
                            fontWeight = FontWeight.ExtraBold,
                            color = kotoColors.accentText
                        )
                        Text(
                            text = "Ngưỡng đậu JLPT mô phỏng: ≥ 60% tổng điểm và ≥ 32% mỗi phần.",
                            fontSize = 12.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                        HorizontalDivider()
                        activeResult.sections.forEach { sec ->
                            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween
                                ) {
                                    Text(sec.labelVi, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold)
                                    Text(
                                        text = "${sec.correct}/${sec.total} (${sec.scorePct}%) · " +
                                            if (sec.passedSection) "Đạt" else "Dưới điểm liệt",
                                        fontSize = 12.5.sp,
                                        fontWeight = FontWeight.Bold,
                                        color = if (sec.passedSection) kotoColors.goodColor else kotoColors.againColor
                                    )
                                }
                                LinearProgressIndicator(
                                    progress = { (sec.scorePct / 100f).coerceIn(0f, 1f) },
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .height(6.dp)
                                        .clip(RoundedCornerShape(999.dp))
                                )
                            }
                        }
                        if (activeResult.wrongVocabIds.isNotEmpty()) {
                            OutlinedButton(
                                onClick = {
                                    if (!addedWrongToSrs) {
                                        addedWrongToSrs = true
                                        vm.addWrongVocabToSrs(activeResult.wrongVocabIds)
                                    }
                                },
                                enabled = !addedWrongToSrs,
                                modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                                shape = RoundedCornerShape(12.dp)
                            ) {
                                Icon(painterResource(R.drawable.ic_ui_plus), contentDescription = null, modifier = Modifier.size(16.dp))
                                Spacer(Modifier.width(6.dp))
                                Text(
                                    if (addedWrongToSrs) "Đã thêm từ sai vào SRS"
                                    else "+ Thêm ${activeResult.wrongVocabIds.size} từ sai vào SRS"
                                )
                            }
                        }
                        Button(
                            onClick = {
                                session = null
                                result = null
                                answers = emptyList()
                                currentIdx = 0
                                addedWrongToSrs = false
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Text("Làm đề thi mới")
                        }
                    }
                }
            }

            activeSession != null -> {
                val q = activeSession.questions.getOrNull(currentIdx)
                if (q != null) {
                    val chosen = answers.getOrElse(currentIdx) { -1 }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            "${activeSession.level} · ${sectionLabelVi(q.section)} (${currentIdx + 1}/${activeSession.questions.size})",
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Bold,
                            color = kotoColors.accentText
                        )
                        Surface(
                            shape = RoundedCornerShape(999.dp),
                            color = if (remainingSecs < 60) kotoColors.againBg else MaterialTheme.colorScheme.primaryContainer
                        ) {
                            Text(
                                text = formatCountdown(remainingSecs),
                                fontSize = 12.5.sp,
                                fontWeight = FontWeight.ExtraBold,
                                color = if (remainingSecs < 60) kotoColors.againFg else MaterialTheme.colorScheme.onPrimaryContainer,
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp)
                            )
                        }
                    }
                    LinearProgressIndicator(
                        progress = { (currentIdx + 1).toFloat() / activeSession.questions.size.coerceAtLeast(1).toFloat() },
                        modifier = Modifier.fillMaxWidth().height(6.dp).clip(RoundedCornerShape(999.dp))
                    )
                    Card(
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                        border = kotoCardBorder(),
                        shape = RoundedCornerShape(18.dp),
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Column(
                            modifier = Modifier.padding(16.dp),
                            verticalArrangement = Arrangement.spacedBy(12.dp)
                        ) {
                            if (q.passageContext.isNotBlank()) {
                                Surface(
                                    shape = RoundedCornerShape(12.dp),
                                    color = MaterialTheme.colorScheme.surfaceVariant,
                                    modifier = Modifier.fillMaxWidth()
                                ) {
                                    Text(
                                        text = q.passageContext,
                                        fontSize = 13.5.sp,
                                        lineHeight = 20.sp,
                                        modifier = Modifier.padding(12.dp)
                                    )
                                }
                            }
                            if (q.audioText.isNotBlank()) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    Button(
                                        onClick = { vm.speakWithRate(q.audioText, if (slowRate) 0.75f else 1.0f) },
                                        modifier = Modifier.heightIn(min = 44.dp),
                                        shape = RoundedCornerShape(10.dp)
                                    ) {
                                        Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(16.dp))
                                        Spacer(Modifier.width(6.dp))
                                        Text("Nghe câu hỏi")
                                    }
                                    FilterChip(
                                        selected = slowRate,
                                        onClick = { slowRate = !slowRate },
                                        label = { Text(if (slowRate) "0.75x" else "1.0x") }
                                    )
                                }
                            }
                            Text(q.prompt, fontSize = 18.sp, fontWeight = FontWeight.Bold, lineHeight = 25.sp)
                            q.options.forEachIndexed { oIdx, opt ->
                                val isChosen = chosen == oIdx
                                OutlinedButton(
                                    onClick = {
                                        answers = answers.toMutableList().apply {
                                            if (currentIdx in indices) this[currentIdx] = oIdx
                                        }
                                    },
                                    modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 10.dp),
                                    shape = RoundedCornerShape(12.dp),
                                    border = BorderStroke(
                                        if (isChosen) 2.dp else 1.dp,
                                        if (isChosen) MaterialTheme.colorScheme.primary else kotoColors.borderStrong
                                    ),
                                    colors = ButtonDefaults.outlinedButtonColors(
                                        containerColor = if (isChosen) MaterialTheme.colorScheme.primaryContainer else Color.Transparent
                                    )
                                ) {
                                    Row(
                                        modifier = Modifier.fillMaxWidth(),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(10.dp)
                                    ) {
                                        Surface(shape = RoundedCornerShape(6.dp), color = MaterialTheme.colorScheme.surface) {
                                            Text(
                                                OPTION_LETTERS.getOrElse(oIdx) { "${oIdx + 1}" },
                                                fontSize = 11.sp,
                                                fontWeight = FontWeight.Bold,
                                                modifier = Modifier.padding(horizontal = 7.dp, vertical = 3.dp)
                                            )
                                        }
                                        Text(opt, modifier = Modifier.weight(1f), textAlign = TextAlign.Start, fontWeight = FontWeight.SemiBold)
                                    }
                                }
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp)
                            ) {
                                OutlinedButton(
                                    onClick = { if (currentIdx > 0) currentIdx -= 1 },
                                    enabled = currentIdx > 0,
                                    modifier = Modifier.weight(1f).heightIn(min = 46.dp)
                                ) { Text("Câu trước") }
                                if (currentIdx + 1 < activeSession.questions.size) {
                                    Button(
                                        onClick = { currentIdx += 1 },
                                        modifier = Modifier.weight(1f).heightIn(min = 46.dp)
                                    ) { Text("Câu tiếp") }
                                } else {
                                    Button(
                                        onClick = finishExam,
                                        modifier = Modifier.weight(1f).heightIn(min = 46.dp)
                                    ) { Text("Nộp bài") }
                                }
                            }
                            TextButton(
                                onClick = finishExam,
                                modifier = Modifier.align(Alignment.End)
                            ) {
                                val answeredCount = answers.count { it >= 0 }
                                Text("Nộp sớm ($answeredCount/${activeSession.questions.size} câu)", fontSize = 12.sp)
                            }
                        }
                    }
                }
            }

            else -> {
                Card(
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                    border = kotoCardBorder(),
                    shape = RoundedCornerShape(20.dp),
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Column(
                        modifier = Modifier.padding(18.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Text("Thi thử JLPT Offline", fontSize = 19.sp, fontWeight = FontWeight.ExtraBold)
                        Text(
                            "Gồm 4 phần: Từ vựng/Chữ Hán, Ngữ pháp, Đọc hiểu và Nghe hiểu (phát âm trực tiếp trên máy).",
                            fontSize = 13.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                        Text("Chọn cấp độ", fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        Row(
                            modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            MOCK_LEVELS.forEach { lvl ->
                                FilterChip(
                                    selected = selectedLevel == lvl,
                                    onClick = { selectedLevel = lvl },
                                    label = { Text(lvl, fontWeight = FontWeight.Bold) }
                                )
                            }
                        }
                        Text("Thời lượng", fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            MOCK_PRESETS.forEach { (key, lbl) ->
                                FilterChip(
                                    selected = selectedPreset == key,
                                    onClick = { selectedPreset = key },
                                    label = { Text(lbl, fontSize = 12.sp) }
                                )
                            }
                        }
                        Spacer(Modifier.height(4.dp))
                        Button(
                            onClick = {
                                loading = true
                                scope.launch {
                                    val generated = vm.generateJlptMockExam(selectedLevel, selectedPreset)
                                    session = generated
                                    answers = List(generated?.questions?.size ?: 0) { -1 }
                                    currentIdx = 0
                                    remainingSecs = generated?.durationSecs ?: 0
                                    result = null
                                    addedWrongToSrs = false
                                    loading = false
                                }
                            },
                            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
                            shape = RoundedCornerShape(12.dp)
                        ) {
                            Icon(painterResource(R.drawable.ic_ui_play), contentDescription = null, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(8.dp))
                            Text("Bắt đầu thi thử $selectedLevel", fontWeight = FontWeight.Bold)
                        }
                    }
                }
            }
        }
    }
}
