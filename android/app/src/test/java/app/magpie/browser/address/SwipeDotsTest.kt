package app.magpie.browser.address

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SwipeDotsTest {
    @Test
    fun smallTabCountsShowAllDotsWithoutEdgeFades() {
        val window = dotWindow(total = 5, current = 2)

        assertEquals(0..4, window.indices)
        assertFalse(window.fadeStart)
        assertFalse(window.fadeEnd)
    }

    @Test
    fun largeTabCountsWindowToSevenDotsWithFadingEdges() {
        val atStart = dotWindow(total = 20, current = 0)
        val inMiddle = dotWindow(total = 20, current = 10)
        val atEnd = dotWindow(total = 20, current = 19)

        assertEquals(0..6, atStart.indices)
        assertFalse(atStart.fadeStart)
        assertTrue(atStart.fadeEnd)

        assertEquals(7..13, inMiddle.indices)
        assertTrue(inMiddle.fadeStart)
        assertTrue(inMiddle.fadeEnd)

        assertEquals(13..19, atEnd.indices)
        assertTrue(atEnd.fadeStart)
        assertFalse(atEnd.fadeEnd)
    }
}
