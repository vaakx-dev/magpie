package app.magpie.browser.report

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Typeface
import kotlin.math.max
import kotlin.math.min

enum class MarkupTool(val label: String) {
    Draw("Draw"),
    Text("Text"),
    Hide("Hide"),
}

data class Swatch(val label: String, val argb: Int)

val INK_SWATCHES = listOf(
    Swatch("Red", 0xFFEF4444.toInt()),
    Swatch("Amber", 0xFFF59E0B.toInt()),
    Swatch("White", 0xFFF2F2F2.toInt()),
    Swatch("Black", 0xFF141414.toInt()),
)

val DEFAULT_INK = INK_SWATCHES.first().argb

private const val LIGHT_INK_THRESHOLD = 0.5f
internal const val STROKE_WIDTH_RATIO = 0.008f
private const val MIN_STROKE_PX = 4f
internal const val CALLOUT_TEXT_RATIO = 0.032f
private const val MIN_CALLOUT_TEXT_PX = 24f
internal const val CALLOUT_PADDING_H_RATIO = 0.55f
internal const val CALLOUT_PADDING_V_RATIO = 0.35f
internal const val CALLOUT_CORNER_RATIO = 0.28f

data class Point(val x: Float, val y: Float)

sealed interface Mark {
    data class Stroke(val points: List<Point>, val colorArgb: Int) : Mark

    data class Hide(val left: Float, val top: Float, val right: Float, val bottom: Float, val colorArgb: Int) : Mark

    data class Callout(val id: Long, val text: String, val x: Float, val y: Float, val colorArgb: Int) : Mark
}

fun normalizedHide(start: Point, end: Point, colorArgb: Int): Mark.Hide = Mark.Hide(
    left = min(start.x, end.x).coerceIn(0f, 1f),
    top = min(start.y, end.y).coerceIn(0f, 1f),
    right = max(start.x, end.x).coerceIn(0f, 1f),
    bottom = max(start.y, end.y).coerceIn(0f, 1f),
    colorArgb = colorArgb,
)

fun contrastTextArgb(backgroundArgb: Int): Int {
    val r = ((backgroundArgb shr 16) and 0xFF) / 255f
    val g = ((backgroundArgb shr 8) and 0xFF) / 255f
    val b = (backgroundArgb and 0xFF) / 255f
    val luminance = 0.299f * r + 0.587f * g + 0.114f * b
    return if (luminance > LIGHT_INK_THRESHOLD) 0xFF141414.toInt() else 0xFFF2F2F2.toInt()
}

private fun drawStroke(canvas: Canvas, stroke: Mark.Stroke, width: Float, height: Float) {
    if (stroke.points.isEmpty()) return
    val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = stroke.colorArgb
        style = Paint.Style.STROKE
        strokeWidth = max(MIN_STROKE_PX, min(width, height) * STROKE_WIDTH_RATIO)
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    if (stroke.points.size == 1) {
        val p = stroke.points.first()
        canvas.drawPoint(p.x * width, p.y * height, paint)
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
    canvas.drawPath(path, paint)
}

private fun drawHide(canvas: Canvas, hide: Mark.Hide, width: Float, height: Float) {
    val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = hide.colorArgb
        style = Paint.Style.FILL
    }
    canvas.drawRect(hide.left * width, hide.top * height, hide.right * width, hide.bottom * height, paint)
}

private fun drawCallout(canvas: Canvas, callout: Mark.Callout, width: Float, height: Float) {
    if (callout.text.isBlank()) return
    val textSize = max(MIN_CALLOUT_TEXT_PX, min(width, height) * CALLOUT_TEXT_RATIO)
    val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = contrastTextArgb(callout.colorArgb)
        this.textSize = textSize
        typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
    }
    val boxPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = callout.colorArgb
        style = Paint.Style.FILL
    }
    val textWidth = textPaint.measureText(callout.text)
    val metrics = textPaint.fontMetrics
    val textHeight = metrics.descent - metrics.ascent
    val padH = textSize * CALLOUT_PADDING_H_RATIO
    val padV = textSize * CALLOUT_PADDING_V_RATIO
    val boxWidth = textWidth + padH * 2f
    val boxHeight = textHeight + padV * 2f
    val cx = (callout.x * width).coerceIn(boxWidth / 2f, max(boxWidth / 2f, width - boxWidth / 2f))
    val cy = (callout.y * height).coerceIn(boxHeight / 2f, max(boxHeight / 2f, height - boxHeight / 2f))
    val rect = RectF(cx - boxWidth / 2f, cy - boxHeight / 2f, cx + boxWidth / 2f, cy + boxHeight / 2f)
    val corner = textSize * CALLOUT_CORNER_RATIO
    canvas.drawRoundRect(rect, corner, corner, boxPaint)
    val baseline = rect.top + padV - metrics.ascent
    canvas.drawText(callout.text, rect.left + padH, baseline, textPaint)
}

fun compositeBitmap(source: Bitmap, marks: List<Mark>): Bitmap {
    val output = source.copy(Bitmap.Config.ARGB_8888, true)
    val canvas = Canvas(output)
    val width = output.width.toFloat()
    val height = output.height.toFloat()
    marks.forEach { mark ->
        when (mark) {
            is Mark.Stroke -> drawStroke(canvas, mark, width, height)
            is Mark.Hide -> drawHide(canvas, mark, width, height)
            is Mark.Callout -> drawCallout(canvas, mark, width, height)
        }
    }
    return output
}
