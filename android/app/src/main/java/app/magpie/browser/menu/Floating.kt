package app.magpie.browser.menu

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.HAIRLINE

private val WIDTH = 260.dp
private val GAP = 6.dp

private class Margins(val gapPx: Int, val topPx: Int, val bottomPx: Int)

private class Beside(private val side: MenuSide, private val edge: Edge, private val margins: Margins) : PopupPositionProvider {
    var roomPx by mutableIntStateOf(Int.MAX_VALUE)
        private set

    override fun calculatePosition(
        anchorBounds: IntRect,
        windowSize: IntSize,
        layoutDirection: LayoutDirection,
        popupContentSize: IntSize,
    ): IntOffset {
        val x = when (side) {
            MenuSide.Left -> anchorBounds.left
            MenuSide.Right -> anchorBounds.right - popupContentSize.width
        }
        val y = when (edge) {
            Edge.Bottom -> above(anchorBounds, popupContentSize)
            Edge.Top -> below(anchorBounds, windowSize)
        }
        return IntOffset(x, y)
    }

    private fun above(anchor: IntRect, content: IntSize): Int {
        val bottom = anchor.top - margins.gapPx
        roomPx = bottom - margins.topPx
        return maxOf(margins.topPx, bottom - content.height)
    }

    private fun below(anchor: IntRect, window: IntSize): Int {
        val top = anchor.bottom + margins.gapPx
        roomPx = window.height - margins.bottomPx - top
        return top
    }
}

private fun Modifier.onBack(action: () -> Unit): Modifier = onPreviewKeyEvent { event ->
    if (event.key != Key.Back) return@onPreviewKeyEvent false
    if (event.type == KeyEventType.KeyUp) action()
    true
}

@Composable
fun Floating(side: MenuSide, edge: Edge, onDismiss: () -> Unit, onBack: () -> Unit = onDismiss, content: @Composable ColumnScope.() -> Unit) {
    val density = LocalDensity.current
    val topPx = WindowInsets.statusBars.getTop(density)
    val bottomPx = WindowInsets.navigationBars.getBottom(density)
    val position = remember(side, edge, density, topPx, bottomPx) {
        Beside(side, edge, Margins(with(density) { GAP.roundToPx() }, topPx, bottomPx))
    }
    val maxHeight = with(density) { position.roomPx.toDp() }
    Popup(
        popupPositionProvider = position,
        onDismissRequest = onDismiss,
        properties = PopupProperties(focusable = true, dismissOnBackPress = false),
    ) {
        val focus = remember { FocusRequester() }
        LaunchedEffect(focus) { focus.requestFocus() }
        Surface(
            shape = CARD_SHAPE,
            color = MaterialTheme.colorScheme.surface,
            contentColor = MaterialTheme.colorScheme.onSurface,
            border = BorderStroke(HAIRLINE, MaterialTheme.colorScheme.outlineVariant),
            shadowElevation = 10.dp,
            modifier = Modifier.width(WIDTH).heightIn(max = maxHeight).focusRequester(focus).onBack(onBack).focusable(),
        ) {
            Column(Modifier.verticalScroll(rememberScrollState()).padding(PANEL_PADDING), content = content)
        }
    }
}
