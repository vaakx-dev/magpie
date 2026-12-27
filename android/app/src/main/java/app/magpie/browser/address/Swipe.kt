package app.magpie.browser.address

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.input.pointer.util.addPointerInputChange
import androidx.compose.ui.unit.Velocity
import androidx.compose.ui.unit.dp
import kotlin.math.abs

enum class Axis { Across, Vertical }

val SWIPE_TAB_DISTANCE = 60.dp
private const val NEW_TAB_PULL = 1.5f

internal enum class PullTarget { Previous, Next, New }

internal data class TabPull(val target: PullTarget, val ready: Boolean)

internal fun tabPull(index: Int, count: Int, distance: Float): TabPull? {
    if (distance == 0f || index !in -1 until count || (index == -1 && count != 0)) return null
    if (distance > 0f) return if (index > 0) TabPull(PullTarget.Previous, distance >= 1f) else null
    if (index < count - 1) return TabPull(PullTarget.Next, distance <= -1f)
    return TabPull(PullTarget.New, distance <= -NEW_TAB_PULL)
}

class Swipe {
    var axis by mutableStateOf<Axis?>(null)
        private set
    var offset by mutableStateOf(Offset.Zero)
        private set

    fun move(total: Offset) {
        axis = axis ?: if (abs(total.x) > abs(total.y)) Axis.Across else Axis.Vertical
        offset = total
    }

    fun reset() {
        axis = null
        offset = Offset.Zero
    }
}

class Gesture(
    val onTap: () -> Unit,
    val onMove: (Offset) -> Unit,
    val onRelease: (Offset, Velocity) -> Unit,
    val onLongPress: (() -> Unit)? = null,
)

fun Modifier.gesture(current: State<Gesture>): Modifier = pointerInput(Unit) {
    awaitEachGesture {
        val down = awaitFirstDown()
        val gesture = current.value
        val tracker = VelocityTracker().apply { addPointerInputChange(down) }
        val longPressAt = down.uptimeMillis + viewConfiguration.longPressTimeoutMillis
        var lastTime = down.uptimeMillis
        var total = Offset.Zero
        var dragging = false
        var longPressed = false
        while (true) {
            val event = if (!dragging && !longPressed && gesture.onLongPress != null) {
                val remaining = (longPressAt - lastTime).coerceAtLeast(1L)
                withTimeoutOrNull(remaining) { awaitPointerEvent() }
            } else {
                awaitPointerEvent()
            }
            if (event == null) {
                longPressed = true
                gesture.onLongPress?.invoke()
                continue
            }
            val change = event.changes.find { it.id == down.id }
            if (change == null || change.isConsumed || event.changes.size > 1) {
                if (!longPressed) gesture.onRelease(Offset.Zero, Velocity.Zero)
                break
            }
            lastTime = change.uptimeMillis
            tracker.addPointerInputChange(change)
            if (!change.pressed) {
                if (longPressed) {
                    change.consume()
                } else if (dragging) {
                    gesture.onRelease(total + change.positionChange(), tracker.calculateVelocity())
                } else {
                    gesture.onTap()
                }
                break
            }
            if (longPressed) {
                change.consume()
                continue
            }
            total += change.positionChange()
            dragging = dragging || total.getDistance() > viewConfiguration.touchSlop
            if (dragging) {
                change.consume()
                gesture.onMove(total)
            }
        }
    }
}
