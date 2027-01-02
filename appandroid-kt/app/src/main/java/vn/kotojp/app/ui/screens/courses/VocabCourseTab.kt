package vn.kotojp.app.ui.screens.courses

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.kotojp_core.LessonSummary
import vn.kotojp.app.ui.theme.LocalKotoColors
import vn.kotojp.app.ui.theme.kotoCardBorder

@Composable
internal fun VocabCourseTab(
    lessons: List<LessonSummary>,
    levelFilter: String,
    onStudyLesson: (Int) -> Unit,
    onOpenLessonVocab: (Int) -> Unit
) {
    val kotoColors = LocalKotoColors.current
    val filteredLessons = remember(lessons, levelFilter) {
        if (levelFilter.isEmpty()) lessons
        else lessons.filter { it.level == levelFilter }
    }

    if (filteredLessons.isEmpty()) {
        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(
                "Chưa có dữ liệu bài học.",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                fontSize = 14.sp
            )
        }
        return
    }

    LazyColumn(
        verticalArrangement = Arrangement.spacedBy(10.dp),
        contentPadding = PaddingValues(bottom = 12.dp)
    ) {
        items(
            items = filteredLessons,
            key = { it.lesson },
            contentType = { "course_card" }
        ) { l ->
            val pct = if (l.total > 0) l.mastered.toFloat() / l.total.toFloat() else 0f
            val pctInt = (pct * 100f).toInt()
            val (lvlBg, lvlFg) = when (l.level) {
                "N5" -> kotoColors.n5Bg to kotoColors.n5Fg
                "N4" -> kotoColors.n4Bg to kotoColors.n4Fg
                "N2" -> kotoColors.n2Bg to kotoColors.n2Fg
                "N1" -> kotoColors.n1Bg to kotoColors.n1Fg
                else -> kotoColors.easyBg to kotoColors.easyFg
            }
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                border = kotoCardBorder(),
                shape = RoundedCornerShape(16.dp)
            ) {
                Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text("Bài ${l.lesson}", fontWeight = FontWeight.Bold, color = kotoColors.accentText)
                            Surface(shape = RoundedCornerShape(999.dp), color = lvlBg) {
                                Text(
                                    text = l.level,
                                    fontSize = 11.sp,
                                    fontWeight = FontWeight.Bold,
                                    color = lvlFg,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                                )
                            }
                        }
                        Text(
                            "${l.mastered}/${l.total} ($pctInt%)",
                            fontSize = 12.sp,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                    Text(l.title, fontWeight = FontWeight.SemiBold, maxLines = 2, overflow = TextOverflow.Ellipsis)
                    LinearProgressIndicator(
                        progress = { pct },
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(6.dp)
                            .clip(RoundedCornerShape(999.dp)),
                        color = kotoColors.accentText,
                        trackColor = MaterialTheme.colorScheme.surfaceVariant
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        OutlinedButton(
                            onClick = { onOpenLessonVocab(l.lesson) },
                            modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                            contentPadding = PaddingValues(horizontal = 8.dp),
                            shape = RoundedCornerShape(10.dp)
                        ) {
                            Text("Xem từ", fontSize = 13.sp, maxLines = 1, softWrap = false)
                        }
                        if (l.due > 0) {
                            Button(
                                onClick = { onStudyLesson(l.lesson) },
                                modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                                contentPadding = PaddingValues(horizontal = 8.dp),
                                shape = RoundedCornerShape(10.dp)
                            ) {
                                Text("Ôn thẻ (${l.due})", fontSize = 13.sp, maxLines = 1, softWrap = false)
                            }
                        } else {
                            OutlinedButton(
                                onClick = { onStudyLesson(l.lesson) },
                                modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                                contentPadding = PaddingValues(horizontal = 8.dp),
                                shape = RoundedCornerShape(10.dp)
                            ) {
                                Text("Ôn lại bài", fontSize = 13.sp, maxLines = 1, softWrap = false)
                            }
                        }
                    }
                }
            }
        }
    }
}
