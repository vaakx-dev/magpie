package app.magpie.browser.browser

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class LifecycleTest {
    @Test
    fun exitAlwaysClosesPrivateTabsAndClearsDataOnlyWhenConfigured() {
        val defaultExit = exitPlan(clearOnExit = false)
        assertTrue(defaultExit.closePrivateTabs)
        assertFalse(defaultExit.clearBrowsingData)

        val clearingExit = exitPlan(clearOnExit = true)
        assertTrue(clearingExit.closePrivateTabs)
        assertTrue(clearingExit.clearBrowsingData)
    }

    @Test
    fun exitsOnRootBackWhenPrivateTabsExistOrClearOnExitIsEnabled() {
        assertFalse(shouldExitOnRootBack(hasPrivateTabs = false, clearOnExit = false))
        assertTrue(shouldExitOnRootBack(hasPrivateTabs = true, clearOnExit = false))
        assertTrue(shouldExitOnRootBack(hasPrivateTabs = false, clearOnExit = true))
        assertTrue(shouldExitOnRootBack(hasPrivateTabs = true, clearOnExit = true))
    }
}
