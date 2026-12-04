package app.magpie.browser.theme

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class CountTest {
    @Test
    fun countsAboveNinetyNineCollapseToOverflow() {
        assertEquals("7", badge(7))
        assertEquals("99", badge(99))
        assertEquals("99+", badge(100))
        assertEquals("99+", badge(4321))
    }

    @Test
    fun longerLabelsShrinkToStayInsideTheFrame() {
        val single = textSize(badge(7))
        val double = textSize(badge(42))
        val overflow = textSize(badge(500))
        assertTrue(single > double)
        assertTrue(double > overflow)
    }
}
