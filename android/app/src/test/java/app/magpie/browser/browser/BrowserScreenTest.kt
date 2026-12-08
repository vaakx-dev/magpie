package app.magpie.browser.browser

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
}
