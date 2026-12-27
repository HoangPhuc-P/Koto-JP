package vn.kotojp.app.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.kotojp_core.DailyStat
import uniffi.kotojp_core.LessonSummary
import uniffi.kotojp_core.RubySegment
import vn.kotojp.app.ui.theme.LocalKotoColors

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun FuriganaText(
    segments: List<RubySegment>,
    modifier: Modifier = Modifier,
    fontSizeSp: Float = 30f
) {
    val accent = LocalKotoColors.current.accentText
    FlowRow(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(2.dp),
        verticalArrangement = Arrangement.Bottom
    ) {
        segments.forEach { seg ->
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    text = seg.ruby ?: "",
                    fontSize = (fontSizeSp * 0.38f).sp,
                    color = accent,
                    fontWeight = FontWeight.SemiBold,
                    lineHeight = (fontSizeSp * 0.44f).sp,
                    maxLines = 1,
                    softWrap = false
                )
                Text(
                    text = seg.base,
                    fontSize = fontSizeSp.sp,
                    fontWeight = FontWeight.Bold,
                    color = MaterialTheme.colorScheme.onSurface,
                    maxLines = 1,
                    softWrap = false
                )
            }
        }
    }
}

@Composable
fun Heatmap30Days(days: List<DailyStat>, modifier: Modifier = Modifier) {
    if (days.isEmpty()) {
        Text(
            "Chưa có dữ liệu hoạt động 30 ngày.",
            fontSize = 12.5.sp,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        return
    }
    val kotoColors = LocalKotoColors.current
    val activeDays = remember(days) { days.count { it.count > 0 } }
    val rows = remember(days) { days.chunked(15) }
    val legendColors = remember(kotoColors) {
        listOf(
            kotoColors.heatmap0,
            kotoColors.heatmap1,
            kotoColors.heatmap2,
            kotoColors.heatmap3,
            kotoColors.heatmap4
        )
    }

    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(5.dp)
    ) {
        rows.forEach { rowDays ->
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                rowDays.forEach { d ->
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(18.dp)
                            .clip(RoundedCornerShape(4.dp))
                            .background(kotoColors.heatmapColor(d.count))
                            .semantics {
                                contentDescription = "${d.date}: ${d.count} lượt ôn"
                            }
                    )
                }
                repeat((15 - rowDays.size).coerceAtLeast(0)) {
                    Spacer(modifier = Modifier.weight(1f))
                }
            }
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 4.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(
                text = "Hoạt động $activeDays/${days.size} ngày",
                fontSize = 11.5.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f)
            )
            Row(
                horizontalArrangement = Arrangement.spacedBy(3.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text("Ít", fontSize = 10.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                legendColors.forEach { col ->
                    Box(
                        modifier = Modifier
                            .size(10.dp)
                            .clip(RoundedCornerShape(2.dp))
                            .background(col)
                    )
                }
                Text("Nhiều", fontSize = 10.5.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LessonPickerSheet(
    lessons: List<LessonSummary>,
    selectedLesson: Int,
    onSelect: (Int) -> Unit,
    onDismiss: () -> Unit
) {
    val totalAll = remember(lessons) { lessons.sumOf { it.total } }
    val groupedLessons = remember(lessons) {
        val levelOrder = listOf("N5", "N4", "N3", "N2", "N1", "CUSTOM")
        val byLevel = lessons.groupBy { l ->
            when {
                l.lesson == 0 || l.level.equals("CUSTOM", ignoreCase = true) -> "CUSTOM"
                l.level in levelOrder -> l.level
                else -> "CUSTOM"
            }
        }
        levelOrder.mapNotNull { lvl ->
            val items = byLevel[lvl].orEmpty()
            if (items.isEmpty()) null else Triple(lvl, items, items.sumOf { it.total })
        }
    }

    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(horizontal = 20.dp, vertical = 8.dp)
        ) {
            Text("Chọn bài học", fontWeight = FontWeight.Bold, fontSize = 18.sp)
            Spacer(Modifier.height(10.dp))
            LazyColumn(
                modifier = Modifier.heightIn(max = 420.dp),
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                item(key = "lesson_all", contentType = "all_row") {
                    val isSel = selectedLesson == -1
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (isSel) MaterialTheme.colorScheme.primaryContainer else Color.Transparent)
                            .clickable { onSelect(-1); onDismiss() }
                            .padding(horizontal = 12.dp, vertical = 14.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            "Tất cả bài học (${lessons.size} bài)",
                            fontWeight = if (isSel) FontWeight.Bold else FontWeight.Medium,
                            color = if (isSel) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurface,
                            modifier = Modifier.weight(1f)
                        )
                        Text("$totalAll từ", fontSize = 12.sp)
                    }
                    HorizontalDivider()
                }
                groupedLessons.forEach { (lvl, groupItems, groupWords) ->
                    val headerLabel = if (lvl == "CUSTOM") "Từ của tôi" else lvl
                    item(key = "header_$lvl", contentType = "level_header") {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(top = 10.dp, bottom = 4.dp, start = 4.dp, end = 4.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                text = headerLabel,
                                fontSize = 12.5.sp,
                                fontWeight = FontWeight.ExtraBold,
                                color = MaterialTheme.colorScheme.primary
                            )
                            Text(
                                text = "${groupItems.size} bài · $groupWords từ",
                                fontSize = 11.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        }
                    }
                    items(
                        items = groupItems,
                        key = { it.lesson },
                        contentType = { "lesson_row" }
                    ) { l ->
                        val isSel = selectedLesson == l.lesson
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(10.dp))
                                .background(if (isSel) MaterialTheme.colorScheme.primaryContainer else Color.Transparent)
                                .clickable { onSelect(l.lesson); onDismiss() }
                                .padding(horizontal = 12.dp, vertical = 12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                text = if (l.lesson == 0) l.title.ifBlank { "Từ của tôi" } else "Bài ${l.lesson} · ${l.title}",
                                fontWeight = if (isSel) FontWeight.Bold else FontWeight.Medium,
                                fontSize = 14.sp,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                                color = if (isSel) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurface,
                                modifier = Modifier
                                    .weight(1f)
                                    .padding(end = 8.dp)
                            )
                            Text(
                                "${l.total} từ",
                                fontSize = 12.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant
                            )
                        }
                    }
                }
            }
            Spacer(Modifier.height(12.dp))
        }
    }
}
