package app.magpie.browser.browser

import app.magpie.browser.settings.MemoryPreferences
import app.magpie.browser.settings.Settings
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SwitcherStateTest {
    private val personal = Space("personal", "Personal", Profile.Named("p", "Personal"))
    private val work = Space("work", "Work", personal.profile)
    private val state = SwitcherState(personal)
    private val article = Page(personal, "https://docs.example.com/one", "Notes")
    private val secret = article.copy(space = Space.PRIVATE, title = "Private notes")

    private data class Page(
        override val space: Space,
        override val url: String,
        override val title: String,
        override val pinned: Boolean = false,
    ) : SwitcherTab

    @Test
    fun stripCardsAndSearchStayInOrdinarySpacesEvenWithSharedProfiles() {
        val disguised = Space.PRIVATE.copy(id = "alias")
        val spaces = ordinarySpaces(listOf(personal, Space.PRIVATE, work, disguised))
        val tabs = listOf(article, secret, article.copy(space = work), secret.copy(space = disguised))
        assertEquals(listOf(personal, work), spaces)
        assertEquals(listOf(article), state.tabsIn(tabs, personal))
        assertTrue(state.tabsIn(tabs, Space.PRIVATE).isEmpty())
        state.query = "NOTES"
        assertEquals(listOf(article), state.bands(state.visible(tabs, personal)).single().tabs)
        state.pick(Mode.Private)
        assertEquals(listOf(secret), state.visible(tabs, personal))
        state.selection = setOf(1L)
        state.query = "Private notes"
        for (mode in listOf(Mode.Archive, Mode.RecentlyClosed, Mode.Saved, Mode.Spaces)) {
            state.pick(mode)
            assertEquals(Mode.Private, state.mode)
            assertEquals(listOf(secret), state.visible(tabs, personal))
        }
        state.pick(Mode.Tabs)
        assertEquals(listOf(article), state.visible(tabs, personal))
        state.pick(Mode.Archive)
        assertNull(state.selection)
        assertEquals("", state.query)
        assertTrue(state.visible(tabs, personal).isEmpty())
    }

    @Test
    fun pinsAreSeparateAndSiteCloseOnlyTargetsMatchingUnpinnedTabs() {
        val pin = article.copy(pinned = true)
        val second = article.copy(url = "https://DOCS.example.com/two")
        val other = article.copy(url = "https://example.com")
        val tabs = listOf(article, pin, other, second)
        assertEquals(listOf("Pinned", "Today"), state.bands(tabs).map { it.label })
        state.grouped = true
        val grouped = state.bands(tabs)
        assertEquals(listOf("Pinned", "docs.example.com (2)", "example.com (1)"), grouped.map { it.label })
        assertEquals(listOf(pin, other), tabs - grouped[1].closable.toSet())
        state.query = "two"
        assertEquals(listOf(second), state.bands(tabs).single().closable)
    }

    @Test
    fun shortRowsRestImmediatelyAboveDockInReadingOrder() {
        fun positions(view: SwitcherView, vararg heights: Int): List<Int> {
            val result = IntArray(heights.size)
            with(switcherRows(view, Mode.Tabs)) {
                with(androidx.compose.ui.unit.Density(1f)) { arrange(768, heights, result) }
            }
            return result.toList()
        }
        assertEquals(listOf(530), positions(SwitcherView.Grid, 238))
        assertEquals(listOf(282, 530), positions(SwitcherView.Grid, 238, 238))
        assertEquals(listOf(652, 712), positions(SwitcherView.Sidebar, 56, 56))
    }

    @Test
    fun gridFitsTwoCardsButSidebarAndLibrariesAlwaysUseRows() {
        assertEquals(1, switcherColumns(SwitcherView.Grid, Mode.Tabs, 313))
        assertEquals(2, switcherColumns(SwitcherView.Grid, Mode.Tabs, 314))
        assertEquals(2, switcherColumns(SwitcherView.Grid, Mode.Private, 412))
        assertEquals(1, switcherColumns(SwitcherView.Grid, Mode.RecentlyClosed, 412))
        assertEquals(1, switcherColumns(SwitcherView.Sidebar, Mode.Tabs, 600))
        assertEquals(337, sidebarWidth(412))
        assertEquals(390, sidebarWidth(800))
        assertEquals(224, sidebarWidth(280))
    }

    @Test
    fun groupingLeavesOtherLastAndNeverGroupsPrivate() {
        val blank = article.copy(url = "", title = "New tab")
        state.grouped = true
        assertEquals(listOf("docs.example.com (1)", "Other (1)"), state.bands(listOf(blank, article)).map { it.label })
        state.pick(Mode.Private)
        assertEquals("Today", state.bands(listOf(secret)).single().label)
    }

    @Test
    fun swipesRequireDistanceOrSustainedMotionInTheSameDirection() {
        assertFalse(shouldDismiss(31f, 900f))
        assertFalse(shouldDismiss(-45f, 900f))
        assertTrue(shouldDismiss(-31.5f, -600f))
        assertTrue(shouldDismiss(90f, 0f))
    }

    @Test
    fun existingInstallStartsInGridWithoutArchivingAndRetainsChangedPreferences() {
        val preferences = MemoryPreferences().apply { edit().putBoolean("onboarding_done", true).apply() }
        val settings = Settings(preferences)
        assertEquals(SwitcherView.Grid, settings.switcherView)
        assertEquals(AutoArchive.Never, settings.autoArchive)
        settings.autoArchive = AutoArchive.Week
        settings.switcherView = SwitcherView.Compact
        val reopened = Settings(preferences)
        assertEquals(SwitcherView.Compact, reopened.switcherView)
        assertEquals(AutoArchive.Week, reopened.autoArchive)
        reopened.switcherView = SwitcherView.Sidebar
        assertEquals(SwitcherView.Sidebar, Settings(preferences).switcherView)
    }

    @Test
    fun archiveHonorsExactCutoffsAndExcludesUnknownAgesPinsAndPrivate() {
        val now = 4_000_000_000L
        val archive = ArchivedTabs()
        val tab = SavedTab(article.url, article.title, lastActiveAt = 1)
        assertFalse(archive.archive(personal, tab, AutoArchive.Never, now))
        assertFalse(archive.archive(personal, tab.copy(lastActiveAt = 0), AutoArchive.Day, now))
        assertFalse(archive.archive(personal, tab.copy(pinned = true), AutoArchive.Day, now))
        assertFalse(archive.archive(Space.PRIVATE, tab, AutoArchive.Day, now))
        val ages = mapOf(AutoArchive.HalfDay to 43_200_000L, AutoArchive.Day to 86_400_000L,
            AutoArchive.Week to 604_800_000L, AutoArchive.Month to 2_592_000_000L)
        for ((interval, age) in ages) {
            assertFalse(archive.archive(work, tab.copy(lastActiveAt = now - age + 1), interval, now))
            assertTrue(archive.archive(work, tab.copy(lastActiveAt = now - age), interval, now))
        }
        assertEquals(4, archive.items.size)
        val closed = ClosedTabs()
        closed.push(ClosedBatch(listOf(ClosedTab(Space.PRIVATE.id, tab, 0))))
        assertNull(closed.pop())
    }
}
