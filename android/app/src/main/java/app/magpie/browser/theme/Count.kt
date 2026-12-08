package app.magpie.browser.theme

import android.graphics.Paint
import android.graphics.Rect
import android.graphics.Typeface
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

enum class Outline { Solid, Dashed }

private const val MAX_SHOWN = 99
private val SIZE = 20.dp
private val STROKE = 1.75.dp
private val CORNER = 4.dp
private val DASH = floatArrayOf(6f, 4f)
private val TEXT_SIZES = listOf(11.dp, 10.dp, 7.5.dp)
private const val FONT = "sans-serif-medium"

fun tabCount(count: Int): String = if (count == 1) "1 tab" else "$count tabs"

fun badge(count: Int): String = if (count > MAX_SHOWN) "$MAX_SHOWN+" else count.toString()

internal fun textSize(label: String) = TEXT_SIZES[(label.length - 1).coerceAtMost(TEXT_SIZES.lastIndex)]

private fun DrawScope.frame(color: Color, outline: Outline) {
    val width = STROKE.toPx()
    val dashes = if (outline == Outline.Dashed) PathEffect.dashPathEffect(DASH) else null
    drawRoundRect(
        color,
        topLeft = Offset(width / 2, width / 2),
        size = Size(size.width - width, size.height - width),
        cornerRadius = CornerRadius(CORNER.toPx()),
        style = Stroke(width, pathEffect = dashes),
    )
}

private fun DrawScope.label(text: String, color: Color, paint: Paint) {
    paint.color = color.toArgb()
    paint.textSize = textSize(text).toPx()
    val ink = Rect().also { paint.getTextBounds(text, 0, text.length, it) }
    val x = center.x - ink.exactCenterX()
    val y = center.y - ink.exactCenterY()
    drawIntoCanvas { it.nativeCanvas.drawText(text, x, y, paint) }
}

@Composable
fun Count(count: Int, outline: Outline = Outline.Solid) {
    val color = LocalContentColor.current
    val paint = remember {
        Paint(Paint.ANTI_ALIAS_FLAG or Paint.SUBPIXEL_TEXT_FLAG).apply {
            typeface = Typeface.create(FONT, Typeface.NORMAL)
            fontFeatureSettings = "tnum"
        }
    }
    val text = badge(count)
    Box(
        Modifier.size(SIZE)
            .semantics { contentDescription = tabCount(count) }
            .drawBehind {
                frame(color, outline)
                label(text, color, paint)
            },
    )
}
