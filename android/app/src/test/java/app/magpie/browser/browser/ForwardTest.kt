package app.magpie.browser.browser

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.mozilla.geckoview.PanZoomController as Pan

class ForwardTest {
    @Test
    fun contentHandlersCarouselsAndOverscrollOptOutKeepTheirGestures() {
        val horizontal = Pan.OVERSCROLL_FLAG_HORIZONTAL
        assertTrue(allowsForward(Pan.INPUT_RESULT_HANDLED, Pan.SCROLLABLE_FLAG_BOTTOM, horizontal))
        assertTrue(allowsForward(Pan.INPUT_RESULT_UNHANDLED, 0, horizontal))
        assertFalse(allowsForward(Pan.INPUT_RESULT_HANDLED_CONTENT, 0, horizontal))
        assertFalse(allowsForward(Pan.INPUT_RESULT_HANDLED, Pan.SCROLLABLE_FLAG_LEFT, horizontal))
        assertFalse(allowsForward(Pan.INPUT_RESULT_HANDLED, Pan.SCROLLABLE_FLAG_RIGHT, horizontal))
        assertFalse(allowsForward(Pan.INPUT_RESULT_HANDLED, 0, Pan.OVERSCROLL_FLAG_VERTICAL))
    }

    @Test
    fun waitsForGeckoAndRejectsAnInitiallyVerticalDrag() {
        val pull = ForwardPull(240f, 100f, 8f)
        assertEquals(0f, pull.distance(150f, 100f))
        pull.allowed = true
        assertEquals(100f, pull.distance(140f, 104f))
        val scroll = ForwardPull(240f, 100f, 8f)
        scroll.distance(238f, 120f)
        scroll.allowed = true
        assertEquals(0f, scroll.distance(100f, 120f))
    }
}
