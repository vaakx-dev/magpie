package app.magpie.browser.favicon

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.PlatformTextStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.storage.Retention
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.host

private val TILE_THRESHOLD = 40.dp
private const val ICON_FRACTION = 2f / 3f
private const val MONOGRAM_FRACTION = 0.44f
private const val NO_LETTER = "·"

val LocalFavicons = staticCompositionLocalOf<Favicons> { error("Favicons are not provided") }

private fun monogram(url: String): String = host(url).firstOrNull()?.uppercase() ?: NO_LETTER

@Composable
fun Favicon(url: String, size: Dp, retention: Retention = Retention.Disk) {
    val shape = if (size >= TILE_THRESHOLD) CONTROL_SHAPE else INNER_SHAPE
    Box(
        Modifier.size(size).clip(shape).background(MaterialTheme.colorScheme.surfaceVariant),
        contentAlignment = Alignment.Center,
    ) {
        val fontSize = with(LocalDensity.current) { (size * MONOGRAM_FRACTION).toSp() }
        SiteMark(url, size * ICON_FRACTION, fontSize, retention)
    }
}

@Composable
internal fun SiteMark(url: String, size: Dp = 32.dp, fontSize: TextUnit = 20.sp, retention: Retention = Retention.Disk) {
    val favicons = LocalFavicons.current
    val origin = remember(url) { Origin.of(url) }
    val icon by produceState(origin?.let(favicons::cached), origin, favicons.revision) {
        value = origin?.let(favicons::cached)
        value = origin?.let { favicons.icon(it, retention) }
    }
    when (val loaded = icon) {
        null -> {
            Text(
                monogram(url),
                style = TextStyle(
                    fontSize = fontSize,
                    lineHeight = fontSize,
                    fontWeight = FontWeight.SemiBold,
                    letterSpacing = 0.sp,
                    textAlign = TextAlign.Center,
                    platformStyle = PlatformTextStyle(includeFontPadding = false),
                    lineHeightStyle = LineHeightStyle(
                        alignment = LineHeightStyle.Alignment.Center,
                        trim = LineHeightStyle.Trim.Both,
                    ),
                ),
            )
        }
        else -> Image(loaded, null, Modifier.size(size), filterQuality = FilterQuality.Medium)
    }
}
