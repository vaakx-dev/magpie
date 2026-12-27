package app.magpie.browser.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material.ripple.RippleAlpha
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalRippleConfiguration
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RippleConfiguration
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.PlatformTextStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.LineHeightStyle
import app.magpie.browser.settings.ThemeMode

data class UiTokens(
    val page: Color,
    val canvas: Color,
    val onInk: Color,
    val raisedHover: Color,
    val raisedFocus: Color,
    val hairline: Color,
    val indicator: Color,
    val switchOff: Color,
)

private data class Palette(
    val page: Color,
    val canvas: Color,
    val surface: Color,
    val raised: Color,
    val selected: Color,
    val text: Color,
    val muted: Color,
    val faint: Color,
    val border: Color,
    val scrim: Color,
    val tokens: UiTokens,
)

private val LIGHT = Palette(
    page = Color(0xFFEEEEEE),
    canvas = Color(0xFFF7F7F7),
    surface = Color(0xFFFFFFFF),
    raised = Color(0xFFEAEAEA),
    selected = Color(0xFFFFFFFF),
    text = Color(0xFF141414),
    muted = Color(0xFF666666),
    faint = Color(0xFFA3A3A3),
    border = Color(0xFFE8E8E8),
    scrim = Color(0x2E141414),
    tokens = UiTokens(
        page = Color(0xFFEEEEEE),
        canvas = Color(0xFFF7F7F7),
        onInk = Color(0xFFFFFFFF),
        raisedHover = Color(0xFFDDDDDD),
        raisedFocus = Color(0xFFD5D5D5),
        hairline = Color(0xFFECECEC),
        indicator = Color(0x8C141414),
        switchOff = Color(0xFFB7B7B7),
    ),
)

private val DARK = Palette(
    page = Color(0xFF141414),
    canvas = Color(0xFF1A1A1A),
    surface = Color(0xFF1F1F1F),
    raised = Color(0xFF2A2A2A),
    selected = Color(0xFF4A4A4A),
    text = Color(0xFFF2F2F2),
    muted = Color(0xFF969696),
    faint = Color(0xFF6B6B6B),
    border = Color(0xFF343434),
    scrim = Color(0x66000000),
    tokens = UiTokens(
        page = Color(0xFF141414),
        canvas = Color(0xFF1A1A1A),
        onInk = Color(0xFF141414),
        raisedHover = Color(0xFF363636),
        raisedFocus = Color(0xFF3E3E3E),
        hairline = Color(0xFF303030),
        indicator = Color(0x8CF2F2F2),
        switchOff = Color(0xFF5A5A5A),
    ),
)

val LocalUiTokens = staticCompositionLocalOf { DARK.tokens }
val LocalDarkTheme = staticCompositionLocalOf { true }

private val OPTICAL_PLATFORM_STYLE = PlatformTextStyle(includeFontPadding = false)
private val OPTICAL_LINE_HEIGHT_STYLE = LineHeightStyle(
    alignment = LineHeightStyle.Alignment.Center,
    trim = LineHeightStyle.Trim.Both,
)

private fun TextStyle.optical(): TextStyle = copy(
    platformStyle = OPTICAL_PLATFORM_STYLE,
    lineHeightStyle = OPTICAL_LINE_HEIGHT_STYLE,
)

private val BASE_TYPOGRAPHY = Typography()
private val MAGPIE_TYPOGRAPHY = Typography(
    displayLarge = BASE_TYPOGRAPHY.displayLarge.optical(),
    displayMedium = BASE_TYPOGRAPHY.displayMedium.optical(),
    displaySmall = BASE_TYPOGRAPHY.displaySmall.optical(),
    headlineLarge = BASE_TYPOGRAPHY.headlineLarge.optical(),
    headlineMedium = BASE_TYPOGRAPHY.headlineMedium.optical(),
    headlineSmall = BASE_TYPOGRAPHY.headlineSmall.optical(),
    titleLarge = BASE_TYPOGRAPHY.titleLarge.optical(),
    titleMedium = BASE_TYPOGRAPHY.titleMedium.optical(),
    titleSmall = BASE_TYPOGRAPHY.titleSmall.optical(),
    bodyLarge = BASE_TYPOGRAPHY.bodyLarge.optical(),
    bodyMedium = BASE_TYPOGRAPHY.bodyMedium.optical(),
    bodySmall = BASE_TYPOGRAPHY.bodySmall.optical(),
    labelLarge = BASE_TYPOGRAPHY.labelLarge.optical(),
    labelMedium = BASE_TYPOGRAPHY.labelMedium.optical(),
    labelSmall = BASE_TYPOGRAPHY.labelSmall.optical(),
)

private val SUBTLE_RIPPLE_ALPHA = RippleAlpha(
    draggedAlpha = 0.08f,
    focusedAlpha = 0.06f,
    hoveredAlpha = 0.05f,
    pressedAlpha = 0.08f,
)

private fun Palette.scheme(dark: Boolean): ColorScheme {
    val base = if (dark) darkColorScheme() else lightColorScheme()
    return base.copy(
        primary = text,
        onPrimary = tokens.onInk,
        primaryContainer = raised,
        onPrimaryContainer = text,
        secondary = muted,
        onSecondary = tokens.onInk,
        secondaryContainer = raised,
        onSecondaryContainer = text,
        tertiary = muted,
        onTertiary = tokens.onInk,
        background = canvas,
        onBackground = text,
        surface = surface,
        onSurface = text,
        surfaceVariant = raised,
        onSurfaceVariant = muted,
        surfaceTint = Color.Transparent,
        surfaceBright = surface,
        surfaceDim = page,
        surfaceContainerLowest = page,
        surfaceContainerLow = canvas,
        surfaceContainer = surface,
        surfaceContainerHigh = selected,
        surfaceContainerHighest = raised,
        inverseSurface = text,
        inverseOnSurface = tokens.onInk,
        outline = faint,
        outlineVariant = border,
        scrim = scrim,
        error = text,
        onError = tokens.onInk,
    )
}

private fun palette(dark: Boolean): Palette = if (dark) DARK else LIGHT

fun ThemeMode.dark(systemDark: Boolean): Boolean = when (this) {
    ThemeMode.System -> systemDark
    ThemeMode.Light -> false
    ThemeMode.Dark -> true
}

@Composable
fun ThemeMode.dark(): Boolean = dark(isSystemInDarkTheme())

val ColorScheme.selectedSurface: Color get() = surfaceContainerHigh

fun frame(dark: Boolean): Color = palette(dark).page

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun MagpieTheme(mode: ThemeMode, content: @Composable () -> Unit) {
    val dark = mode.dark()
    val palette = palette(dark)
    val ripple = RippleConfiguration(color = palette.text, rippleAlpha = SUBTLE_RIPPLE_ALPHA)
    MaterialTheme(colorScheme = palette.scheme(dark), typography = MAGPIE_TYPOGRAPHY) {
        CompositionLocalProvider(
            LocalContentColor provides palette.text,
            LocalUiTokens provides palette.tokens,
            LocalDarkTheme provides dark,
            LocalRippleConfiguration provides ripple,
            content = content,
        )
    }
}
