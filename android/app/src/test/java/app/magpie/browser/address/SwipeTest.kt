package app.magpie.browser.address

import app.magpie.browser.browser.StripTab
import app.magpie.browser.browser.inSpace
import app.magpie.browser.browser.reusableBlank
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SwipeTest {
    private data class Page(override val space: Space, override val untouched: Boolean, override val pinned: Boolean = false) : StripTab

    @Test
    fun newTabRequiresAnIntentionalPullAtReleaseRatherThanTheFurthestTravel() {
        val trace = listOf(-0.3f, -1f, -1.5f, -0.7f, 0f).map { tabPull(1, 2, it) }
        val preview = TabPull(PullTarget.New, false)
        assertEquals(listOf(preview, preview, TabPull(PullTarget.New, true), preview, null), trace)
        assertEquals(TabPull(PullTarget.Next, true), tabPull(0, 2, -1f))
        assertEquals(TabPull(PullTarget.Previous, true), tabPull(1, 2, 1f))
        assertNull(tabPull(0, 2, 2f))
        assertEquals(TabPull(PullTarget.New, true), tabPull(-1, 0, -2f))
    }

    @Test
    fun endOfStripAndBlankReuseAreScopedEvenWithInterleavedPrivateAndPinnedTabs() {
        val work = Space("work", "Work", Profile.Named("shared", "Shared"))
        val personal = work.copy(id = "personal")
        val last = Page(work, false)
        val tabs = listOf(last, Page(personal, true), Page(Space.PRIVATE, true), Page(work, false, pinned = true))
        val strip = tabs.inSpace(work)
        assertEquals(TabPull(PullTarget.New, true), tabPull(strip.indexOf(last), strip.size, -2f))
        assertNull(strip.reusableBlank(last))
        val home = Page(work, true)
        val withHome = (listOf(home) + tabs).inSpace(work)
        assertEquals(home, withHome.reusableBlank(last))
        assertEquals(home, withHome.reusableBlank(home))
        assertEquals(Space.PRIVATE, tabs.inSpace(Space.PRIVATE).reusableBlank(null)?.space)
    }
}
