package app.magpie.browser.browser

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.tween
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.lerp
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Velocity
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.toSize
import app.magpie.browser.settings.Edge
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.math.abs
import kotlin.math.roundToInt

enum class Side(val progress: Float) { Page(0f), Tabs(1f) }

internal const val ZOOM_MS = 220
private const val CAPTURE_WAIT_MS = 180L
private const val MIN_ZOOM_FRACTION = 0.45f
private const val PULL_COMMIT = 0.3f
private val EXPO_OUT = CubicBezierEasing(0.22f, 1f, 0.36f, 1f)
private val PULL_RANGE = 320.dp
private val FLING_PER_SECOND = 500.dp
private val CHROME_SHIFT = 8.dp

private fun firstHalf(progress: Float): Float = (progress * 2).coerceIn(0f, 1f)

private fun secondHalf(progress: Float): Float = (progress * 2 - 1).coerceIn(0f, 1f)

private fun durationMs(from: Float, side: Side): Int = (ZOOM_MS * maxOf(MIN_ZOOM_FRACTION, abs(side.progress - from))).roundToInt()

fun LayoutCoordinates.bounds(): Rect = Rect(positionInRoot(), size.toSize())

class Hero(private val browser: Browser, private val scope: CoroutineScope, density: Density) {
    private val motion = Animatable(Side.Page.progress)
    private var pulled by mutableStateOf<Float?>(null)
    private val cards = mutableStateMapOf<Long, Rect>()
    private val pullRangePx = with(density) { PULL_RANGE.toPx() }
    private val flingPxPerSecond = with(density) { FLING_PER_SECOND.toPx() }
    private val shiftPx = with(density) { CHROME_SHIFT.toPx() }
    private var transition: Job? = null
    private var hidden by mutableStateOf(true)
    var page by mutableStateOf(Rect.Zero)

    private val towardPage: Float get() = when (browser.settings.addressBar) {
        Edge.Top -> 1f
        Edge.Bottom -> -1f
    }

    val progress: Float get() = pulled ?: motion.value
    val shown by derivedStateOf { !hidden && (progress > Side.Page.progress || motion.targetValue > Side.Page.progress) }
    val flying: Boolean get() = progress < Side.Tabs.progress
    val barAlpha: Float get() = 1f - firstHalf(progress)
    val barShift: Float get() = -towardPage * shiftPx * progress
    val dockAlpha: Float get() = secondHalf(progress)
    val dockShift: Float get() = shiftPx * (1f - progress)

    fun place(tab: Tab, bounds: Rect) {
        cards[tab.id] = bounds
    }

    fun forget(tab: Tab) {
        cards.remove(tab.id)
    }

    fun flight(tab: Tab): Rect = lerp(page, cards[tab.id] ?: page, progress)

    fun open() {
        if (browser.locked) return
        if (transition?.isActive == true && !hidden) return
        hidden = false
        val capture = browser.captureActive()
        transition?.cancel()
        transition = scope.launch {
            withTimeoutOrNull(CAPTURE_WAIT_MS) { capture?.join() }
            animate(Side.Tabs)
        }
    }

    fun enter(tab: Tab) {
        browser.select(tab)
        zoomTo(Side.Page)
    }

    fun zoomTo(side: Side) {
        if (side == Side.Tabs) hidden = false
        transition?.cancel()
        transition = scope.launch {
            animate(side)
            if (side == Side.Page) hidden = true
        }
    }

    fun hide() {
        hidden = true
        pulled = null
        transition?.cancel()
        transition = scope.launch { motion.snapTo(Side.Page.progress) }
    }

    fun pull(total: Offset) {
        if (browser.locked) return
        if (pulled == null) {
            hidden = false
            browser.captureActive()
        }
        pulled = fraction(total)
    }

    fun release(total: Offset, velocity: Velocity) {
        val flung = towardPage * velocity.y > flingPxPerSecond
        zoomTo(if (flung || fraction(total) > PULL_COMMIT) Side.Tabs else Side.Page)
    }

    private fun fraction(total: Offset): Float = (towardPage * total.y / pullRangePx).coerceIn(0f, 1f)

    private suspend fun animate(side: Side) {
        val from = progress
        motion.snapTo(from)
        pulled = null
        motion.animateTo(side.progress, tween(durationMs(from, side), easing = EXPO_OUT))
    }
}
