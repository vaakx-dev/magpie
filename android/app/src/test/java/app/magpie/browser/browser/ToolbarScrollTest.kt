package app.magpie.browser.browser

import androidx.compose.runtime.MonotonicFrameClock
import app.magpie.browser.settings.Edge
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withContext
import org.junit.Assert.assertEquals
import org.junit.Test

private class SteppingClock : MonotonicFrameClock {
    private var nowNs = 0L

    override suspend fun <R> withFrameNanos(onFrame: (frameTimeNanos: Long) -> R): R {
        nowNs += 16_000_000L
        return onFrame(nowNs)
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class ToolbarScrollTest {
    @Test
    fun clippingAndTranslationTrackHiddenOffsetForBothEdges() = runTest {
        val scroll = ToolbarScroll(this).apply { maxHeightPx = 160 }

        assertEquals(0, scroll.clippingPx())
        assertEquals(0f, scroll.barTranslationY(Edge.Bottom), 0.001f)
        assertEquals(0f, scroll.barTranslationY(Edge.Top), 0.001f)
        assertEquals(160f, scroll.visiblePx, 0.001f)

        scroll.onDelta(60f, canHide = true)
        advanceUntilIdle()
        assertEquals(-60, scroll.clippingPx())
        assertEquals(60f, scroll.barTranslationY(Edge.Bottom), 0.001f)
        assertEquals(-60f, scroll.barTranslationY(Edge.Top), 0.001f)
        assertEquals(100f, scroll.visiblePx, 0.001f)

        scroll.onDelta(100f, canHide = true)
        advanceUntilIdle()
        assertEquals(-160, scroll.clippingPx())
        assertEquals(160f, scroll.barTranslationY(Edge.Bottom), 0.001f)
        assertEquals(-160f, scroll.barTranslationY(Edge.Top), 0.001f)
        assertEquals(0f, scroll.visiblePx, 0.001f)
    }

    @Test
    fun nearFullHideSnapsClippingToFullMaxHeight() = runTest {
        val scroll = ToolbarScroll(this).apply { maxHeightPx = 160 }

        scroll.onDelta(158f, canHide = true)
        advanceUntilIdle()
        assertEquals(-160, scroll.clippingPx())

        scroll.onDelta(-1f, canHide = true)
        advanceUntilIdle()
        assertEquals(-157, scroll.clippingPx())
    }

    @Test
    fun onEndSnapsToHiddenAtHalfwayAndRevealsBelowHalfway() = runTest {
        withContext(SteppingClock()) {
            val scroll = ToolbarScroll(this).apply { maxHeightPx = 160 }

            scroll.onDelta(79f, canHide = true)
            advanceUntilIdle()
            scroll.onEnd(canHide = true)
            advanceUntilIdle()
            assertEquals(0, scroll.clippingPx())
            assertEquals(0f, scroll.barTranslationY(Edge.Bottom), 0.001f)

            scroll.onDelta(80f, canHide = true)
            advanceUntilIdle()
            scroll.onEnd(canHide = true)
            advanceUntilIdle()
            assertEquals(-160, scroll.clippingPx())
            assertEquals(160f, scroll.barTranslationY(Edge.Bottom), 0.001f)
            assertEquals(-160f, scroll.barTranslationY(Edge.Top), 0.001f)
        }
    }

    @Test
    fun disabledHidingIgnoresDeltasAndRevealsOnEnd() = runTest {
        withContext(SteppingClock()) {
            val scroll = ToolbarScroll(this).apply { maxHeightPx = 160 }

            scroll.onDelta(120f, canHide = false)
            advanceUntilIdle()
            assertEquals(0, scroll.clippingPx())

            scroll.onDelta(120f, canHide = true)
            advanceUntilIdle()
            assertEquals(-120, scroll.clippingPx())

            scroll.onEnd(canHide = false)
            advanceUntilIdle()
            assertEquals(0, scroll.clippingPx())
        }
    }
}
