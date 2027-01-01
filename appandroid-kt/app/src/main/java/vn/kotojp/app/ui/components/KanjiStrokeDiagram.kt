package vn.kotojp.app.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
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
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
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
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import uniffi.kotojp_core.StrokeEvaluation
import uniffi.kotojp_core.StrokePoint
import uniffi.kotojp_core.evaluateKanjiStroke
import vn.kotojp.app.ui.theme.LocalKotoColors
import kotlin.math.roundToInt

private data class ParsedStroke(
    val raw: String,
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
    sizeDp: Int = 148,
    onPracticeScore: ((Int) -> Unit)? = null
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
                    ParsedStroke(d, path, sx, sy)
                }.getOrNull()
            }
    }
    if (parsed.isEmpty()) return

    val total = parsed.size
    var practiceMode by remember(strokePaths) { mutableStateOf(false) }
    var visibleCount by remember(strokePaths) { mutableIntStateOf(total) }
    var isStepping by remember(strokePaths) { mutableStateOf(false) }
    var playing by remember(strokePaths) { mutableStateOf(false) }

    // Interactive practice state
    var practiceIndex by remember(strokePaths) { mutableIntStateOf(0) }
    val activePoints = remember(strokePaths) { mutableStateListOf<StrokePoint>() }
    var acceptedCount by remember(strokePaths) { mutableIntStateOf(0) }
    var lastEval by remember(strokePaths) { mutableStateOf<StrokeEvaluation?>(null) }
    var strokeScoreSum by remember(strokePaths) { mutableIntStateOf(0) }
    val latestOnPracticeScore by rememberUpdatedState(onPracticeScore)

    LaunchedEffect(playing, total, practiceMode) {
        if (!playing || practiceMode) return@LaunchedEffect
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

    val kotoColors = LocalKotoColors.current
    val guideColor = MaterialTheme.colorScheme.outlineVariant
    val doneColor = MaterialTheme.colorScheme.onSurface
    val activeColor = MaterialTheme.colorScheme.secondary
    val inkColor = MaterialTheme.colorScheme.primary
    val padDp = 10f
    val innerDp = (sizeDp - padDp * 2f).coerceAtLeast(24f)
    val density = LocalDensity.current.density

    val toGridPoint: (Offset, Float, Float) -> StrokePoint = { offset, widthPx, heightPx ->
        val padPx = padDp * density
        val usableW = (widthPx - padPx * 2f).coerceAtLeast(10f)
        val usableH = (heightPx - padPx * 2f).coerceAtLeast(10f)
        val gx = ((offset.x - padPx) / usableW * 109f).coerceIn(0f, 109f)
        val gy = ((offset.y - padPx) / usableH * 109f).coerceIn(0f, 109f)
        StrokePoint(gx, gy)
    }

    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            FilterChip(
                selected = !practiceMode,
                onClick = { practiceMode = false },
                label = { Text("Xem nét", fontSize = 12.sp, maxLines = 1, softWrap = false) }
            )
            FilterChip(
                selected = practiceMode,
                onClick = {
                    playing = false
                    practiceMode = true
                },
                label = { Text("Tập viết", fontSize = 12.sp, maxLines = 1, softWrap = false) }
            )
        }

        Row(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Surface(
                shape = RoundedCornerShape(12.dp),
                color = MaterialTheme.colorScheme.surface,
                border = BorderStroke(
                    if (practiceMode) 1.5.dp else 1.dp,
                    if (practiceMode) MaterialTheme.colorScheme.primary else guideColor
                ),
                modifier = Modifier.size(sizeDp.dp)
            ) {
                Box(modifier = Modifier.fillMaxSize()) {
                    val guideVisibleCount = if (practiceMode) acceptedCount else visibleCount
                    val latestGuideVisibleCount by rememberUpdatedState(guideVisibleCount)
                    val latestPracticeMode by rememberUpdatedState(practiceMode)
                    val latestPracticeIndex by rememberUpdatedState(practiceIndex)
                    val latestAcceptedCount by rememberUpdatedState(acceptedCount)
                    val latestIsStepping by rememberUpdatedState(isStepping)
                    val latestVisibleCount by rememberUpdatedState(visibleCount)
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
                                    val gVisible = latestGuideVisibleCount
                                    val pMode = latestPracticeMode
                                    val pIdx = latestPracticeIndex
                                    val aCount = latestAcceptedCount
                                    val stepping = latestIsStepping
                                    val vCount = latestVisibleCount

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

                                    for (i in gVisible until cachedPaths.size) {
                                        val isTarget = pMode && i == pIdx && aCount < total
                                        drawPath(
                                            path = cachedPaths[i],
                                            color = if (isTarget) activeColor.copy(alpha = 0.45f) else guideColor,
                                            style = if (isTarget) activeStroke else guideStroke
                                        )
                                    }
                                    for (i in 0 until gVisible.coerceAtMost(cachedPaths.size)) {
                                        val isActive = !pMode && stepping && i == vCount - 1
                                        drawPath(
                                            path = cachedPaths[i],
                                            color = if (isActive) activeColor else doneColor,
                                            style = if (isActive) activeStroke else doneStroke
                                        )
                                    }
                                }
                            }
                    )

                    if (!practiceMode) {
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
                    } else {
                        Canvas(
                            modifier = Modifier
                                .fillMaxSize()
                                .pointerInput(strokePaths, practiceIndex, acceptedCount) {
                                    if (acceptedCount >= total) return@pointerInput
                                    detectDragGestures(
                                        onDragStart = { start ->
                                            val pt = toGridPoint(start, size.width.toFloat(), size.height.toFloat())
                                            activePoints.clear()
                                            activePoints.add(pt)
                                            lastEval = null
                                        },
                                        onDrag = { change, _ ->
                                            change.consume()
                                            val pt = toGridPoint(change.position, size.width.toFloat(), size.height.toFloat())
                                            activePoints.add(pt)
                                        },
                                        onDragEnd = {
                                            val targetStroke = parsed.getOrNull(practiceIndex)
                                            if (targetStroke != null && activePoints.isNotEmpty()) {
                                                val eval = runCatching {
                                                    evaluateKanjiStroke(targetStroke.raw, activePoints.toList())
                                                }.getOrNull()
                                                lastEval = eval
                                                if (eval?.accepted == true) {
                                                    val nextAccepted = (acceptedCount + 1).coerceAtMost(total)
                                                    strokeScoreSum += eval.score
                                                    acceptedCount = nextAccepted
                                                    practiceIndex = (practiceIndex + 1).coerceAtMost(total)
                                                    activePoints.clear()
                                                    if (nextAccepted >= total && total > 0) {
                                                        latestOnPracticeScore?.invoke((strokeScoreSum / total).coerceIn(0, 100))
                                                    }
                                                }
                                            }
                                        },
                                        onDragCancel = {
                                            activePoints.clear()
                                        }
                                    )
                                }
                        ) {
                            if (activePoints.size >= 2) {
                                val padPx = padDp * density
                                val scaleX = (size.width - padPx * 2f).coerceAtLeast(10f) / 109f
                                val scaleY = (size.height - padPx * 2f).coerceAtLeast(10f) / 109f
                                val userPath = Path().apply {
                                    moveTo(padPx + activePoints[0].x * scaleX, padPx + activePoints[0].y * scaleY)
                                    for (i in 1 until activePoints.size) {
                                        lineTo(padPx + activePoints[i].x * scaleX, padPx + activePoints[i].y * scaleY)
                                    }
                                }
                                drawPath(
                                    path = userPath,
                                    color = inkColor,
                                    style = Stroke(width = 6.0f, cap = StrokeCap.Round, join = StrokeJoin.Round)
                                )
                            }
                        }
                    }
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                if (!practiceMode) {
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
                } else {
                    Text(
                        text = if (acceptedCount >= total) "Hoàn thành $total/$total nét!" else "Vẽ nét ${practiceIndex + 1} / $total",
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.Bold,
                        color = if (acceptedCount >= total) kotoColors.goodColor else MaterialTheme.colorScheme.onSurface
                    )
                    lastEval?.let { ev ->
                        val color = when {
                            ev.accepted -> kotoColors.goodColor
                            !ev.directionOk -> kotoColors.againColor
                            else -> MaterialTheme.colorScheme.secondary
                        }
                        Text(
                            text = "${ev.score}đ · ${ev.feedbackVi}",
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = color
                        )
                    } ?: Text(
                        text = "Kéo ngón tay theo nét tô màu.",
                        fontSize = 11.5.sp,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        OutlinedButton(
                            onClick = {
                                activePoints.clear()
                                lastEval = null
                            },
                            contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp),
                            modifier = Modifier.heightIn(min = 34.dp)
                        ) {
                            Text("Xóa nét", fontSize = 12.sp)
                        }
                        OutlinedButton(
                            onClick = {
                                practiceIndex = 0
                                acceptedCount = 0
                                strokeScoreSum = 0
                                activePoints.clear()
                                lastEval = null
                            },
                            contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp),
                            modifier = Modifier.heightIn(min = 34.dp)
                        ) {
                            Text("Viết lại", fontSize = 12.sp)
                        }
                    }
                }
            }
        }
    }
}
