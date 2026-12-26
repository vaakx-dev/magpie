package app.magpie.browser.browser

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class LifecycleTest {
    @Test
    fun exitAlwaysClosesPrivateTabsAndKeepsNormalTabs() {
        val defaultExit = exitPlan(clearOnExit = false)
        assertTrue(defaultExit.closePrivateTabs)
        assertFalse(defaultExit.clearBrowsingData)
        assertTrue(defaultExit.keepNormalTabs)

        val clearingExit = exitPlan(clearOnExit = true)
        assertTrue(clearingExit.closePrivateTabs)
        assertTrue(clearingExit.clearBrowsingData)
        assertTrue(clearingExit.keepNormalTabs)
    }

    @Test
    fun persistsNormalTabsAndNeverPersistsPrivateTabs() {
        val saved = listOf(SavedTab("https://example.com", "Example", key = "k1"))
        assertEquals(saved, persistedTabs(saved, isPrivateSpace = false))
        assertEquals(emptyList<SavedTab>(), persistedTabs(saved, isPrivateSpace = true))
    }
}
