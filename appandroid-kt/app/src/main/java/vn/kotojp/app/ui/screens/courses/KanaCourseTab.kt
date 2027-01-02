package vn.kotojp.app.ui.screens.courses

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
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
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.kotojp_core.KanaItem
import vn.kotojp.app.R
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder

@Composable
internal fun KanaCourseTab(
    hiragana: List<KanaItem>,
    katakana: List<KanaItem>,
    onSpeak: (String) -> Unit
) {
    var scriptIdx by rememberSaveable { mutableIntStateOf(0) }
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
                                    border = if (isSel) BorderStroke(1.5.dp, LocalKotoColors.current.accentText) else kotoCardBorder(),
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
