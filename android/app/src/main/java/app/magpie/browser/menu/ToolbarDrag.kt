package app.magpie.browser.menu

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp

internal class ToolbarDrag {
    val cells = mutableStateMapOf<Command, Rect>()
    var viewport by mutableStateOf(Rect.Zero)
    var palette by mutableStateOf(Rect.Zero)
    var gap by mutableStateOf(Rect.Zero)
    var source by mutableStateOf<Command?>(null)
    var position by mutableStateOf(Offset.Zero)
    var release: (Command) -> Unit = {}

    val target get() = cells.entries.firstOrNull { position in it.value }?.key
    val after get() = target?.let { cells[it] }?.let { position.x > it.center.x } == true

    fun cancel() {
        source = null
    }

    @Composable
    fun AutoScroll(scroll: ScrollState) {
        val edge = with(LocalDensity.current) { 32.dp.toPx() }
        LaunchedEffect(source) {
            if (source == null) return@LaunchedEffect
            var last = withFrameNanos { it }
            while (source != null) {
                val now = withFrameNanos { it }
                val speed = when {
                    position.y < viewport.top + edge -> -1
                    position.y > viewport.bottom - edge -> 1
                    else -> 0
                }
                if (speed != 0) scroll.scrollBy(speed * edge * 15 * (now - last) / 1e9f)
                last = now
            }
        }
    }
}

@Composable
internal fun Modifier.dragCell(drag: ToolbarDrag, command: Command): Modifier {
    var cell by remember(command) { mutableStateOf<LayoutCoordinates?>(null) }
    DisposableEffect(command) { onDispose { drag.cells.remove(command) } }
    return onGloballyPositioned {
        cell = it
        drag.cells[command] = it.boundsInRoot()
    }.pointerInput(command) {
        detectDragGesturesAfterLongPress(
            onDragStart = { start ->
                cell?.let {
                    drag.position = it.localToRoot(start)
                    drag.source = command
                }
            },
            onDrag = { change, _ -> cell?.let { drag.position = it.localToRoot(change.position) } },
            onDragCancel = drag::cancel,
            onDragEnd = {
                if (drag.source == command && drag.position in drag.viewport) drag.release(command)
                drag.cancel()
            },
        )
    }
}
