package app.magpie.browser.browser

import org.junit.Assert.assertEquals
import org.junit.Test

class BackTest {
    @Test
    fun navigatesHistoryFirstWhenTabCanGoBack() {
        assertEquals(BackAction.GoBack, backAction(canGoBack = true, origin = TabOrigin.User))
        assertEquals(BackAction.GoBack, backAction(canGoBack = true, origin = TabOrigin.Opener(7L)))
        assertEquals(BackAction.GoBack, backAction(canGoBack = true, origin = TabOrigin.External))
    }

    @Test
    fun closesSpawnedTabBackToOpenerWhenAtHistoryRoot() {
        assertEquals(BackAction.CloseToOpener(42L), backAction(canGoBack = false, origin = TabOrigin.Opener(42L)))
    }

    @Test
    fun closesExternalTabAndLeavesAppWhenAtHistoryRoot() {
        assertEquals(BackAction.CloseAndLeaveApp, backAction(canGoBack = false, origin = TabOrigin.External))
    }

    @Test
    fun passesThroughForRegularUserTabsAtHistoryRoot() {
        assertEquals(BackAction.PassThrough, backAction(canGoBack = false, origin = TabOrigin.User))
    }
}
