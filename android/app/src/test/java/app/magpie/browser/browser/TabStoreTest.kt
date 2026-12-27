package app.magpie.browser.browser

import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import app.magpie.browser.storage.JsonFile
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File

class TabStoreTest {
    @get:Rule
    val folder = TemporaryFolder()

    private val killed = CoroutineScope(Job().apply { cancel() })
    private val open = SavedTabs(
        space = "work",
        spaces = listOf(
            SavedSpace("personal", listOf(SavedTab("https://news.example.com", "News")), selected = 0),
            SavedSpace("work", listOf(SavedTab("https://mail.example.com", "Mail")), selected = 0),
        ),
    )
    private val empty = SavedTabs(space = null, spaces = listOf(SavedSpace("personal", emptyList(), null)))

    private fun store(): TabStore = TabStore(JsonFile(File(folder.root, "tabs.json"), killed))

    @Test
    fun openTabsSurviveAProcessKillAfterFlush() {
        val before = store()
        before.restore()
        before.flush(open)
        assertEquals(open, store().restore())
    }

    @Test
    fun startupNeverOverwritesSavedTabsBeforeRestoring() {
        store().apply { restore() }.flush(open)
        val starting = store()
        starting.flush(empty)
        assertEquals(open, starting.restore())
    }

    @Test
    fun aFreshInstallStartsWithNoTabs() {
        assertNull(store().restore())
    }

    @Test
    fun closingTheLastTabPersistsEmptyStateAcrossRestart() {
        val before = store()
        before.restore()
        before.save(open)
        before.flush(empty)
        assertEquals(empty, store().restore())
    }

    @Test
    fun archiveAndRestoreSurviveRestartWithoutDuplicatingOrRecoveringPrivateTabs() {
        val work = Space("work", "Work", Profile.Named("work", "Work"))
        val tab = SavedTab("https://docs.example.com", "Docs", key = "docs", lastActiveAt = 123)
        val entry = ArchivedTab(work.id, tab)
        val invalid = ArchivedTab(Space.PRIVATE.id, tab.copy(title = "Private"))
        store().apply { restore() }.flush(empty.copy(archive = listOf(entry, invalid)))
        val restarted = store()
        val saved = requireNotNull(restarted.restore())
        assertEquals(listOf(entry), saved.archive)
        val archive = ArchivedTabs().apply { load(saved.archive, listOf(work)) }
        val restored = requireNotNull(archive.take(entry, 999))
        assertNull(archive.take(entry, 1000))
        restarted.flush(SavedTabs(work.id, listOf(SavedSpace(work.id, listOf(restored), 0)), archive.items))
        val again = requireNotNull(store().restore())
        assertEquals(emptyList<ArchivedTab>(), again.archive)
        assertEquals(tab.copy(lastActiveAt = 999), again.spaces.single().tabs.single())
    }
}
