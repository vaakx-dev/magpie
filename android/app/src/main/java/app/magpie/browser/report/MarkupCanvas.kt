package app.magpie.browser.report

import android.graphics.Bitmap
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.HAIRLINE
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

private const val MIN_PREVIEW_STROKE_PX = 3f
private const val MIN_PREVIEW_CALLOUT_TEXT_PX = 4f
private const val MIN_HIDE_SPAN = 0.01f

private data class FittedSize(val widthPx: Float, val heightPx: Float)

private fun fitBitmap(bitmapWidth: Int, bitmapHeight: Int, maxWidthPx: Float, maxHeightPx: Float): FittedSize {
    if (bitmapWidth <= 0 || bitmapHeight <= 0 || maxWidthPx <= 0f || maxHeightPx <= 0f) {
        return FittedSize(maxWidthPx, maxHeightPx)
    }
    val scale = min(maxWidthPx / bitmapWidth, maxHeightPx / bitmapHeight)
    return FittedSize(bitmapWidth * scale, bitmapHeight * scale)
}

private fun DrawScope.renderStroke(stroke: Mark.Stroke) {
    if (stroke.points.isEmpty()) return
    val width = size.width
    val height = size.height
    val strokeWidth = max(MIN_PREVIEW_STROKE_PX, min(width, height) * STROKE_WIDTH_RATIO)
    val color = Color(stroke.colorArgb)
    if (stroke.points.size == 1) {
        val point = stroke.points.first()
        drawCircle(color = color, radius = strokeWidth / 2f, center = Offset(point.x * width, point.y * height))
        return
    }
    val path = Path().apply {
        val first = stroke.points.first()
        moveTo(first.x * width, first.y * height)
        for (i in 1 until stroke.points.size) {
            val point = stroke.points[i]
            lineTo(point.x * width, point.y * height)
        }
    }
    drawPath(path, color = color, style = Stroke(width = strokeWidth, cap = StrokeCap.Round, join = StrokeJoin.Round))
}

private fun DrawScope.renderHide(hide: Mark.Hide) {
    val left = hide.left * size.width
    val top = hide.top * size.height
    val width = (hide.right - hide.left) * size.width
    val height = (hide.bottom - hide.top) * size.height
    drawRect(color = Color(hide.colorArgb), topLeft = Offset(left, top), size = Size(width, height))
}

@Composable
private fun CalloutTag(
    callout: Mark.Callout,
    frameWidthPx: Float,
    frameHeightPx: Float,
    interactive: Boolean,
    onTap: () -> Unit,
    onMove: (Float, Float) -> Unit,
) {
    val currentCallout by rememberUpdatedState(callout)
    val currentOnTap by rememberUpdatedState(onTap)
    val currentOnMove by rememberUpdatedState(onMove)
    var tagSize by remember { mutableStateOf(IntSize.Zero) }
    val cx = (callout.x * frameWidthPx).coerceIn(tagSize.width / 2f, max(tagSize.width / 2f, frameWidthPx - tagSize.width / 2f))
    val cy = (callout.y * frameHeightPx).coerceIn(tagSize.height / 2f, max(tagSize.height / 2f, frameHeightPx - tagSize.height / 2f))
    val gesture = if (interactive) {
        Modifier
            .pointerInput(callout.id) {
                detectTapGestures(onTap = { currentOnTap() })
            }
            .pointerInput(callout.id, frameWidthPx, frameHeightPx) {
                detectDragGestures { change, dragAmount ->
                    change.consume()
                    if (frameWidthPx <= 0f || frameHeightPx <= 0f) return@detectDragGestures
                    val nextX = currentCallout.x + dragAmount.x / frameWidthPx
                    val nextY = currentCallout.y + dragAmount.y / frameHeightPx
                    currentOnMove(nextX, nextY)
                }
            }
    } else {
        Modifier
    }
    val density = LocalDensity.current
    val textSizePx = max(MIN_PREVIEW_CALLOUT_TEXT_PX, min(frameWidthPx, frameHeightPx) * CALLOUT_TEXT_RATIO)
    val textSizeSp = with(density) { textSizePx.toSp() }
    val padHDp = with(density) { (textSizePx * CALLOUT_PADDING_H_RATIO).toDp() }
    val padVDp = with(density) { (textSizePx * CALLOUT_PADDING_V_RATIO).toDp() }
    val cornerDp = with(density) { (textSizePx * CALLOUT_CORNER_RATIO).toDp() }
    Box(
        Modifier
            .offset { IntOffset((cx - tagSize.width / 2f).roundToInt(), (cy - tagSize.height / 2f).roundToInt()) }
            .onSizeChanged { tagSize = it }
            .clip(RoundedCornerShape(cornerDp))
            .background(Color(callout.colorArgb))
            .then(gesture)
            .padding(horizontal = padHDp, vertical = padVDp),
    ) {
        Text(
            callout.text,
            color = Color(contrastTextArgb(callout.colorArgb)),
            style = MaterialTheme.typography.labelLarge.copy(fontSize = textSizeSp, lineHeight = textSizeSp * 1.15f),
            fontWeight = FontWeight.Bold,
            maxLines = 1,
            softWrap = false,
        )
    }
}

@Composable
fun AnnotatedScreenshot(
    bitmap: Bitmap?,
    marks: List<Mark>,
    modifier: Modifier = Modifier,
    interactive: Boolean = false,
    tool: MarkupTool = MarkupTool.Draw,
    colorArgb: Int = DEFAULT_INK,
    onAddMark: (Mark) -> Unit = {},
    onRequestTextAt: (Point) -> Unit = {},
    onTapCallout: (Mark.Callout) -> Unit = {},
    onMoveCallout: (Long, Float, Float) -> Unit = { _, _, _ -> },
) {
    val colors = MaterialTheme.colorScheme
    if (bitmap == null) {
        Box(
            modifier.clip(CARD_SHAPE).background(colors.surfaceVariant).border(HAIRLINE, colors.outlineVariant, CARD_SHAPE),
            contentAlignment = Alignment.Center,
        ) {
            Text("No screenshot captured", color = colors.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
        }
        return
    }
    val imageBitmap = remember(bitmap) { bitmap.asImageBitmap() }
    val currentTool by rememberUpdatedState(tool)
    val currentColor by rememberUpdatedState(colorArgb)
    val currentAddMark by rememberUpdatedState(onAddMark)
    val currentRequestText by rememberUpdatedState(onRequestTextAt)
    var activeStroke by remember { mutableStateOf<Mark.Stroke?>(null) }
    var activeHideStart by remember { mutableStateOf<Point?>(null) }
    var activeHideEnd by remember { mutableStateOf<Point?>(null) }

    BoxWithConstraints(modifier, contentAlignment = Alignment.Center) {
        val density = LocalDensity.current
        val maxWidthPx = with(density) { maxWidth.toPx() }
        val maxHeightPx = with(density) { maxHeight.toPx() }
        val fitted = fitBitmap(bitmap.width, bitmap.height, maxWidthPx, maxHeightPx)
        val widthDp = with(density) { fitted.widthPx.toDp() }
        val heightDp = with(density) { fitted.heightPx.toDp() }

        val canvasGesture = if (interactive) {
            Modifier
                .pointerInput(fitted.widthPx, fitted.heightPx) {
                    detectTapGestures { offset ->
                        if (currentTool != MarkupTool.Text) return@detectTapGestures
                        if (fitted.widthPx <= 0f || fitted.heightPx <= 0f) return@detectTapGestures
                        currentRequestText(Point((offset.x / fitted.widthPx).coerceIn(0f, 1f), (offset.y / fitted.heightPx).coerceIn(0f, 1f)))
                    }
                }
                .pointerInput(fitted.widthPx, fitted.heightPx) {
                    detectDragGestures(
                        onDragStart = { start ->
                            if (fitted.widthPx <= 0f || fitted.heightPx <= 0f) return@detectDragGestures
                            val point = Point((start.x / fitted.widthPx).coerceIn(0f, 1f), (start.y / fitted.heightPx).coerceIn(0f, 1f))
                            when (currentTool) {
                                MarkupTool.Draw -> activeStroke = Mark.Stroke(listOf(point), currentColor)
                                MarkupTool.Hide -> {
                                    activeHideStart = point
                                    activeHideEnd = point
                                }
                                MarkupTool.Text -> Unit
                            }
                        },
                        onDrag = { change, _ ->
                            if (fitted.widthPx <= 0f || fitted.heightPx <= 0f) return@detectDragGestures
                            val pos = change.position
                            val point = Point((pos.x / fitted.widthPx).coerceIn(0f, 1f), (pos.y / fitted.heightPx).coerceIn(0f, 1f))
                            when (currentTool) {
                                MarkupTool.Draw -> {
                                    change.consume()
                                    activeStroke = activeStroke?.let { it.copy(points = it.points + point) }
                                }
                                MarkupTool.Hide -> {
                                    change.consume()
                                    activeHideEnd = point
                                }
                                MarkupTool.Text -> Unit
                            }
                        },
                        onDragEnd = {
                            activeStroke?.let { currentAddMark(it) }
                            val start = activeHideStart
                            val end = activeHideEnd
                            if (start != null && end != null) {
                                val box = normalizedHide(start, end, currentColor)
                                if (box.right - box.left >= MIN_HIDE_SPAN || box.bottom - box.top >= MIN_HIDE_SPAN) {
                                    currentAddMark(box)
                                }
                            }
                            activeStroke = null
                            activeHideStart = null
                            activeHideEnd = null
                        },
                        onDragCancel = {
                            activeStroke = null
                            activeHideStart = null
                            activeHideEnd = null
                        },
                    )
                }
        } else {
            Modifier
        }

        Box(
            Modifier
                .size(widthDp, heightDp)
                .clip(CARD_SHAPE)
                .border(HAIRLINE, colors.outlineVariant, CARD_SHAPE),
        ) {
            Image(
                bitmap = imageBitmap,
                contentDescription = "Captured screenshot",
                contentScale = ContentScale.FillBounds,
                modifier = Modifier.fillMaxSize(),
            )
            Canvas(Modifier.fillMaxSize().then(canvasGesture)) {
                marks.forEach { mark ->
                    when (mark) {
                        is Mark.Stroke -> renderStroke(mark)
                        is Mark.Hide -> renderHide(mark)
                        is Mark.Callout -> Unit
                    }
                }
                activeStroke?.let(::renderStroke)
                val start = activeHideStart
                val end = activeHideEnd
                if (start != null && end != null) {
                    renderHide(normalizedHide(start, end, currentColor))
                }
            }
            marks.filterIsInstance<Mark.Callout>().forEach { callout ->
                CalloutTag(
                    callout = callout,
                    frameWidthPx = fitted.widthPx,
                    frameHeightPx = fitted.heightPx,
                    interactive = interactive,
                    onTap = { onTapCallout(callout) },
                    onMove = { x, y -> onMoveCallout(callout.id, x, y) },
                )
            }
        }
    }
}
