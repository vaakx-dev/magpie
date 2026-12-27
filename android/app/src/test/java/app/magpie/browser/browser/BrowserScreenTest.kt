package app.magpie.browser.browser

import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class BrowserScreenTest {
    @Test
    fun opensTypingOnlyForFreshBlankTabWhenSwitcherIsClosed() {
        assertTrue(shouldOpenTyping(tabBlank = true, adopted = false, tabSwitcherOpen = false))
        assertFalse(shouldOpenTyping(tabBlank = false, adopted = false, tabSwitcherOpen = false))
        assertFalse(shouldOpenTyping(tabBlank = true, adopted = true, tabSwitcherOpen = false))
        assertFalse(shouldOpenTyping(tabBlank = true, adopted = false, tabSwitcherOpen = true))
    }

    @Test
    fun pageOverlayBottomFloorsByNavOnlyWhenFloatingWithoutLowerBarOrIme() {
        assertEquals(
            56.dp,
            pageOverlayBottom(floating = false, bottomChrome = 56.dp, navBottom = 24.dp, imeVisible = false, lowerHeight = 0.dp),
        )
        assertEquals(
            0.dp,
            pageOverlayBottom(floating = false, bottomChrome = 0.dp, navBottom = 24.dp, imeVisible = false, lowerHeight = 0.dp),
        )
        assertEquals(
            80.dp,
            pageOverlayBottom(floating = true, bottomChrome = 80.dp, navBottom = 24.dp, imeVisible = false, lowerHeight = 0.dp),
        )
        assertEquals(
            24.dp,
            pageOverlayBottom(floating = true, bottomChrome = 0.dp, navBottom = 24.dp, imeVisible = false, lowerHeight = 0.dp),
        )
        assertEquals(
            0.dp,
            pageOverlayBottom(floating = true, bottomChrome = 0.dp, navBottom = 24.dp, imeVisible = false, lowerHeight = 84.dp),
        )
        assertEquals(
            0.dp,
            pageOverlayBottom(floating = true, bottomChrome = 0.dp, navBottom = 24.dp, imeVisible = true, lowerHeight = 0.dp),
        )
    }
}
