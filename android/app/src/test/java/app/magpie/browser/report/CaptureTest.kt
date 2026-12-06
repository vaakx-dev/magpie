package app.magpie.browser.report

import app.magpie.browser.browser.Panel
import app.magpie.browser.browser.pageUncovered
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class CaptureTest {
    @Test
    fun pageUncoveredOnlyWhenLoadedPageHasNoCoveringOverlay() {
        assertTrue(pageUncovered(onboardingDone = true, tabBlank = false, tabSwitcherOpen = false, panel = null))
        assertTrue(pageUncovered(onboardingDone = true, tabBlank = false, tabSwitcherOpen = false, panel = Panel.Find))

        assertFalse(pageUncovered(onboardingDone = false, tabBlank = false, tabSwitcherOpen = false, panel = null))
        assertFalse(pageUncovered(onboardingDone = true, tabBlank = true, tabSwitcherOpen = false, panel = null))
        assertFalse(pageUncovered(onboardingDone = true, tabBlank = false, tabSwitcherOpen = true, panel = null))

        val coveringPanels = listOf(
            Panel.Settings,
            Panel.Typing,
            Panel.Menu,
            Panel.Site,
            Panel.History,
            Panel.Bookmarks,
            Panel.Downloads,
            Panel.Passwords,
        )
        for (panel in coveringPanels) {
            assertFalse("Expected $panel to cover page", pageUncovered(onboardingDone = true, tabBlank = false, tabSwitcherOpen = false, panel = panel))
        }
    }

    @Test
    fun shouldCompositePageOnlyForWindowCaptureWithVisiblePageView() {
        assertTrue(shouldCompositePage(CaptureSource.Window, hasPageView = true, pageVisible = true))
        assertFalse(shouldCompositePage(CaptureSource.Window, hasPageView = true, pageVisible = false))
        assertFalse(shouldCompositePage(CaptureSource.Window, hasPageView = false, pageVisible = true))
        assertFalse(shouldCompositePage(CaptureSource.PageOnly, hasPageView = true, pageVisible = true))
    }
}
