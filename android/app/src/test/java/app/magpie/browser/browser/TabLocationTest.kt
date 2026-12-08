package app.magpie.browser.browser

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class TabLocationTest {
    @Test
    fun restoredTabIgnoresInitialAboutBlankUntilRealPageCommits() {
        val location = TabLocation()
        location.restore("https://www.youtube.com/watch?v=abc")

        assertEquals("https://www.youtube.com/watch?v=abc", location.prepareWake())
        assertFalse(location.blank)

        assertFalse(location.onLocationChange("about:blank"))
        assertFalse(location.onLocationChange(""))
        assertFalse(location.onLocationChange(null))
        assertEquals("https://www.youtube.com/watch?v=abc", location.current)
        assertEquals("https://www.youtube.com/watch?v=abc", location.reloadTarget())
        assertFalse(location.blank)

        assertTrue(location.onLocationChange("https://m.youtube.com/watch?v=abc"))
        assertEquals("https://m.youtube.com/watch?v=abc", location.current)
        assertNull(location.reloadTarget())
    }

    @Test
    fun revivingLoadedTabAfterProcessKillPreservesUrlAcrossInitialBlank() {
        val location = TabLocation()
        location.startLoad("https://example.com/article")
        assertTrue(location.onLocationChange("https://example.com/article"))
        assertNull(location.pending)

        assertEquals("https://example.com/article", location.prepareWake())
        assertFalse(location.onLocationChange("about:blank"))
        assertEquals("https://example.com/article", location.current)
        assertFalse(location.blank)

        assertTrue(location.onLocationChange("https://example.com/article"))
        assertNull(location.reloadTarget())
    }

    @Test
    fun newBlankTabAndExplicitAboutBlankNavigationStayBlank() {
        val fresh = TabLocation()
        assertNull(fresh.prepareWake())
        assertTrue(fresh.onLocationChange("about:blank"))
        assertTrue(fresh.blank)

        fresh.startLoad("https://example.com")
        assertFalse(fresh.onLocationChange("about:blank"))
        fresh.startLoad("about:blank")
        assertTrue(fresh.onLocationChange("about:blank"))
        assertTrue(fresh.blank)
    }
}
