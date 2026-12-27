package vn.kotojp.app.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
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
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Matrix
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import kotlin.math.roundToInt

private data class ParsedStroke(
    val path: Path,
    val startX: Float,
    val startY: Float
)

private val START_MOVE_RE = Regex("""^[Mm]\s*([+-]?\d*\.?\d+)[,\s]+([+-]?\d*\.?\d+)""")

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun KanjiStrokeDiagram(
    strokePaths: String,
    modifier: Modifier = Modifier,
    sizeDp: Int = 148
) {
    val parsed = remember(strokePaths) {
        strokePaths.lines()
            .map { it.trim() }
            .filter { it.isNotEmpty() }
            .mapNotNull { d ->
                runCatching {
                    val path = PathParser().parsePathString(d).toPath()
                    val m = START_MOVE_RE.find(d)
                    val sx = m?.groupValues?.getOrNull(1)?.toFloatOrNull() ?: 0f
                    val sy = m?.groupValues?.getOrNull(2)?.toFloatOrNull() ?: 0f
                    ParsedStroke(path, sx, sy)
                }.getOrNull()
            }
    }
    if (parsed.isEmpty()) return

    val total = parsed.size
    var visibleCount by remember(strokePaths) { mutableIntStateOf(total) }
    var isStepping by remember(strokePaths) { mutableStateOf(false) }
    var playing by remember(strokePaths) { mutableStateOf(false) }

    LaunchedEffect(playing, total) {
        if (!playing) return@LaunchedEffect
        isStepping = true
        if (visibleCount >= total) visibleCount = 1
        while (playing) {
            delay(650)
            visibleCount = if (visibleCount >= total) {
                playing = false
                total
            } else {
                visibleCount + 1
            }
        }
    }

    val guideColor = MaterialTheme.colorScheme.outlineVariant
    val doneColor = MaterialTheme.colorScheme.onSurface
    val activeColor = MaterialTheme.colorScheme.secondary
    val padDp = 10f
    val innerDp = (sizeDp - padDp * 2f).coerceAtLeast(24f)

    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Surface(
            shape = RoundedCornerShape(12.dp),
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, guideColor),
            modifier = Modifier.size(sizeDp.dp)
        ) {
            Box(modifier = Modifier.fillMaxSize()) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .drawWithCache {
                            val w = size.width
                            val h = size.height
                            val padPx = padDp * density
                            val scale = (w - padPx * 2f).coerceAtLeast(10f) / 109f
                            val dash = PathEffect.dashPathEffect(floatArrayOf(6f, 6f), 0f)
                            val matrix = Matrix().apply {
                                translate(padPx, padPx)
                                scale(scale, scale)
                            }
                            val cachedPaths = parsed.map { stroke ->
                                Path().apply {
                                    addPath(stroke.path)
                                    transform(matrix)
                                }
                            }
                            val guideStroke = Stroke(width = 4.0f, cap = StrokeCap.Round, join = StrokeJoin.Round)
                            val doneStroke = Stroke(width = 5.0f, cap = StrokeCap.Round, join = StrokeJoin.Round)
                            val activeStroke = Stroke(width = 6.5f, cap = StrokeCap.Round, join = StrokeJoin.Round)

                            onDrawBehind {
                                drawLine(
                                    color = guideColor,
                                    start = Offset(w / 2f, 6f),
                                    end = Offset(w / 2f, h - 6f),
                                    strokeWidth = 1.5f,
                                    pathEffect = dash
                                )
                                drawLine(
                                    color = guideColor,
                                    start = Offset(6f, h / 2f),
                                    end = Offset(w - 6f, h / 2f),
                                    strokeWidth = 1.5f,
                                    pathEffect = dash
                                )

                                // Faint guide strokes
                                for (i in visibleCount until cachedPaths.size) {
                                    drawPath(
                                        path = cachedPaths[i],
                                        color = guideColor,
                                        style = guideStroke
                                    )
                                }
                                // Drawn strokes
                                for (i in 0 until visibleCount.coerceAtMost(cachedPaths.size)) {
                                    val isActive = isStepping && i == visibleCount - 1
                                    drawPath(
                                        path = cachedPaths[i],
                                        color = if (isActive) activeColor else doneColor,
                                        style = if (isActive) activeStroke else doneStroke
                                    )
                                }
                            }
                        }
                )
                // Stroke start number dots
                val scaleDp = innerDp / 109f
                for (i in 0 until visibleCount.coerceAtMost(total)) {
                    val isActive = isStepping && i == visibleCount - 1
                    val xDp = (padDp + parsed[i].startX * scaleDp - 7f).coerceIn(1f, sizeDp - 16f)
                    val yDp = (padDp + parsed[i].startY * scaleDp - 7f).coerceIn(1f, sizeDp - 16f)
                    Box(
                        modifier = Modifier
                            .offset {
                                IntOffset(
                                    (xDp * density).roundToInt(),
                                    (yDp * density).roundToInt()
                                )
                            }
                            .size(14.dp)
                            .clip(CircleShape)
                            .background(
                                if (isActive) activeColor else MaterialTheme.colorScheme.primaryContainer
                            ),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = "${i + 1}",
                            fontSize = 8.sp,
                            fontWeight = FontWeight.Bold,
                            color = if (isActive) {
                                MaterialTheme.colorScheme.onSecondary
                            } else {
                                MaterialTheme.colorScheme.onPrimaryContainer
                            }
                        )
                    }
                }
            }
        }

        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(
                text = "Nét $visibleCount / $total",
                fontSize = 12.5.sp,
                fontWeight = FontWeight.Bold
            )
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                OutlinedButton(
                    onClick = {
                        playing = false
                        isStepping = true
                        visibleCount = (visibleCount - 1).coerceAtLeast(1)
                    },
                    contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp),
                    modifier = Modifier.heightIn(min = 34.dp)
                ) {
                    Text("Trước", fontSize = 12.sp)
                }
                Button(
                    onClick = { playing = !playing },
                    contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp),
                    modifier = Modifier.heightIn(min = 34.dp)
                ) {
                    Text(if (playing) "Dừng" else "Phát", fontSize = 12.sp)
                }
                OutlinedButton(
                    onClick = {
                        playing = false
                        isStepping = true
                        visibleCount = if (visibleCount >= total) 1 else visibleCount + 1
                    },
                    contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp),
                    modifier = Modifier.heightIn(min = 34.dp)
                ) {
                    Text("Tiếp", fontSize = 12.sp)
                }
                TextButton(
                    onClick = {
                        playing = false
                        isStepping = false
                        visibleCount = total
                    },
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 4.dp),
                    modifier = Modifier.heightIn(min = 34.dp)
                ) {
                    Text("Tất cả", fontSize = 12.sp)
                }
            }
        }
    }
}
