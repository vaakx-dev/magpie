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
