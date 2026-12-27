package app.magpie.browser.theme

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.ModalBottomSheetProperties
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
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
import app.magpie.browser.settings.MenuStyle

private val SHAPE = RoundedCornerShape(topStart = CARD_CORNER, topEnd = CARD_CORNER)
private val HANDLE_SHAPE = RoundedCornerShape(2.dp)
private val POPUP_GAP = 8.dp
private val POPUP_EDGE_MARGIN = 12.dp
val PANEL_POPUP_WIDTH = 328.dp
@OptIn(ExperimentalMaterial3Api::class)
private val STOPS = setOf(SheetValue.Hidden, SheetValue.Expanded)

internal data class PopupBounds(val gapPx: Int, val topPx: Int, val bottomPx: Int, val widthPx: Int)

internal class AnchorBeside(private val side: MenuSide, private val edge: Edge, private val bounds: PopupBounds) : PopupPositionProvider {
    var roomPx by mutableIntStateOf(Int.MAX_VALUE)
        private set

    override fun calculatePosition(
        anchorBounds: IntRect,
        windowSize: IntSize,
        layoutDirection: LayoutDirection,
        popupContentSize: IntSize,
    ): IntOffset {
        val maxX = (bounds.widthPx - popupContentSize.width - bounds.gapPx).coerceAtLeast(bounds.gapPx)
        val rawX = when (side) {
            MenuSide.Left -> anchorBounds.left
            MenuSide.Right -> anchorBounds.right - popupContentSize.width
        }
        val x = rawX.coerceIn(bounds.gapPx, maxX)
        val y = when (edge) {
            Edge.Bottom -> above(anchorBounds, popupContentSize)
            Edge.Top -> below(anchorBounds)
        }
        return IntOffset(x, y)
    }

    private fun above(anchor: IntRect, content: IntSize): Int {
        val bottom = minOf(anchor.top - bounds.gapPx, bounds.bottomPx)
        roomPx = (bottom - bounds.topPx).coerceAtLeast(0)
        return maxOf(bounds.topPx, bottom - content.height)
    }

    private fun below(anchor: IntRect): Int {
        val top = maxOf(anchor.bottom + bounds.gapPx, bounds.topPx)
        roomPx = (bounds.bottomPx - top).coerceAtLeast(0)
        return top
    }
}

private fun Modifier.onBackKey(action: () -> Unit): Modifier = onPreviewKeyEvent { event ->
    if (event.key != Key.Back) return@onPreviewKeyEvent false
    if (event.type == KeyEventType.KeyUp) action()
    true
}

@Composable
private fun Handle() {
    Box(Modifier.padding(vertical = 10.dp).size(32.dp, 4.dp).clip(HANDLE_SHAPE).background(MaterialTheme.colorScheme.outline.copy(alpha = 0.55f)))
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Sheet(onDismiss: () -> Unit, onBack: (() -> Unit)? = null, content: @Composable ColumnScope.() -> Unit) {
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        properties = ModalBottomSheetProperties(shouldDismissOnBackPress = onBack == null),
        sheetState = rememberBottomSheetState(initialValue = SheetValue.Hidden, enabledValues = STOPS),
        shape = SHAPE,
        containerColor = MaterialTheme.colorScheme.surface,
        tonalElevation = 0.dp,
        scrimColor = MaterialTheme.colorScheme.scrim,
        dragHandle = { Handle() },
    ) {
        SyncDialogSystemBars()
        if (onBack != null) BackHandler(onBack = onBack)
        Column(Modifier.navigationBarsPadding().padding(bottom = 12.dp), content = content)
        ToastHost()
    }
}

@Composable
fun FloatingPanel(
    side: MenuSide,
    edge: Edge,
    width: Dp = PANEL_POPUP_WIDTH,
    onDismiss: () -> Unit,
    onBack: (() -> Unit)? = null,
    content: @Composable () -> Unit,
) {
    val density = LocalDensity.current
    val window = LocalWindowInfo.current.containerSize
    val screenWidth = with(density) { window.width.toDp() }
    val clampedWidth = minOf(width, (screenWidth - POPUP_EDGE_MARGIN * 2).coerceAtLeast(220.dp))
    val gapPx = with(density) { POPUP_GAP.roundToPx() }
    val topInsetPx = maxOf(WindowInsets.statusBars.getTop(density), WindowInsets.displayCutout.getTop(density))
    val bottomInsetPx = maxOf(WindowInsets.navigationBars.getBottom(density), WindowInsets.ime.getBottom(density))
    val topPx = topInsetPx + gapPx
    val bottomPx = (window.height - bottomInsetPx - gapPx).coerceAtLeast(topPx)
    val bounds = PopupBounds(gapPx, topPx, bottomPx, window.width)
    val position = remember(side, edge, bounds) { AnchorBeside(side, edge, bounds) }
    val maxHeight = with(density) { position.roomPx.toDp() }
    val customBack = onBack != null
    Popup(
        popupPositionProvider = position,
        onDismissRequest = onDismiss,
        properties = PopupProperties(focusable = true, dismissOnBackPress = !customBack),
    ) {
        val backModifier = if (onBack != null) {
            val focus = remember { FocusRequester() }
            LaunchedEffect(focus) { focus.requestFocus() }
            Modifier.focusRequester(focus).onBackKey(onBack).focusable()
        } else {
            Modifier
        }
        Surface(
            shape = CARD_SHAPE,
            color = MaterialTheme.colorScheme.surface,
            contentColor = MaterialTheme.colorScheme.onSurface,
            border = BorderStroke(HAIRLINE, MaterialTheme.colorScheme.outlineVariant),
            shadowElevation = 10.dp,
            modifier = Modifier.width(clampedWidth).heightIn(max = maxHeight).then(backModifier),
            content = content,
        )
    }
}

@Composable
fun MenuPanel(
    style: MenuStyle,
    side: MenuSide,
    edge: Edge,
    onDismiss: () -> Unit,
    popupWidth: Dp = PANEL_POPUP_WIDTH,
    content: @Composable ColumnScope.() -> Unit,
) {
    when (style) {
        MenuStyle.Sheet -> Sheet(onDismiss, content = content)
        MenuStyle.Popup -> FloatingPanel(side, edge, popupWidth, onDismiss) {
            Column(Modifier.padding(vertical = 8.dp), content = content)
        }
    }
}

@Composable
fun Title(text: String, modifier: Modifier = Modifier) {
    Text(
        text,
        modifier = modifier.padding(horizontal = GUTTER, vertical = 8.dp),
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        style = MaterialTheme.typography.titleMedium,
        fontWeight = FontWeight.SemiBold,
    )
}

@Composable
fun Note(text: String) {
    Text(
        text,
        modifier = Modifier.padding(horizontal = GUTTER, vertical = 12.dp),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}
