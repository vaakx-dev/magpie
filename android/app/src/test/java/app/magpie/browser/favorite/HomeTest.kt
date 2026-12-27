package app.magpie.browser.favorite

import app.magpie.browser.settings.HomeAction
import app.magpie.browser.settings.MemoryPreferences
import app.magpie.browser.settings.Settings
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class HomeTest {
    @Test
    fun blankHidesButDoesNotDestroyShortcutsAndModuleChoicesSurviveRestart() {
        val prefs = MemoryPreferences()
        val favorites = Favorites(prefs)
        val settings = Settings(prefs)
        val sites = (1..12).map { Favorite("https://site$it.example/path", "Site $it") }
        sites.forEach { favorites.addShortcut(requireNotNull(shortcut(it.title, it.url.removePrefix("https://")))) }
        settings.homeActions = setOf(HomeAction.Downloads, HomeAction.PrivateTab)
        settings.homeRecent = true
        settings.useBlankHome()
        val restored = Settings(prefs)
        assertTrue(restored.blankHome)
        assertEquals(setOf(HomeAction.Downloads, HomeAction.PrivateTab), restored.homeActions)
        assertEquals(sites, Favorites(prefs).list.takeLast(12))
        restored.homeRecent = true
        assertTrue(Settings(prefs).homeRecent && !Settings(prefs).homeFavorites)
        assertNull(shortcut("Invalid", "not a url"))
    }
}
