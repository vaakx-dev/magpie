package app.magpie.browser.prompt

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DialogLimitTest {
    @Test
    fun aPageThatKeepsOpeningDialogsCanBeSilencedUntilItNavigates() {
        val limit = DialogLimit()
        repeat(2) { assertTrue(limit.admit()) }
        assertFalse(limit.repeating)
        assertTrue(limit.admit())
        assertTrue(limit.repeating)

        limit.blocked = true
        assertFalse(limit.admit())

        limit.reset()
        assertTrue(limit.admit())
        assertFalse(limit.repeating)
    }
}
