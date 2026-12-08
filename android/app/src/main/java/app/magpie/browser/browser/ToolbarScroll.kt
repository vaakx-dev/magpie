package app.magpie.browser.browser

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue
import app.magpie.browser.settings.Edge
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

private const val SNAP_DURATION_MS = 180
private const val SNAP_THRESHOLD = 0.5f
private const val FULL_HIDE_TOLERANCE_PX = 2

class ToolbarScroll(private val scope: CoroutineScope) {
    private val offset = Animatable(0f)
    private var snapJob: Job? = null
    var maxHeightPx by mutableIntStateOf(0)

    val hiddenPx: Float
        get() = offset.value.coerceIn(0f, maxHeightPx.toFloat())

    val visiblePx: Float
        get() = (maxHeightPx - hiddenPx).coerceAtLeast(0f)

    fun onDelta(deltaY: Float, canHide: Boolean) {
        if (!canHide || maxHeightPx <= 0) return
        snapJob?.cancel()
        val next = (offset.value + deltaY).coerceIn(0f, maxHeightPx.toFloat())
        scope.launch { offset.snapTo(next) }
    }

    fun onEnd(canHide: Boolean) {
        if (!canHide || maxHeightPx <= 0) return reveal()
        val target = if (offset.value >= maxHeightPx * SNAP_THRESHOLD) maxHeightPx.toFloat() else 0f
        animateTo(target)
    }

    fun reveal() {
        animateTo(0f)
    }

    fun snapVisible() {
        snapJob?.cancel()
        scope.launch { offset.snapTo(0f) }
    }

    fun barTranslationY(edge: Edge): Float = when (edge) {
        Edge.Top -> -hiddenPx
        Edge.Bottom -> hiddenPx
    }

    fun clippingPx(): Int {
        val hidden = hiddenPx.roundToInt()
        val nearHidden = hidden > 0 && maxHeightPx - hidden <= FULL_HIDE_TOLERANCE_PX
        return if (nearHidden) -maxHeightPx else -hidden
    }

    private fun animateTo(target: Float) {
        snapJob?.cancel()
        snapJob = scope.launch { offset.animateTo(target, tween(SNAP_DURATION_MS)) }
    }
}
