package app.magpie.browser.favorite

import app.magpie.browser.settings.HomeAction
import app.magpie.browser.settings.MemoryPreferences
import app.magpie.browser.settings.Settings
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class HomeTest {
    @Test
    fun rowsKeepStoreAndActionOrderWithExactlyOneTrailingAddOnlyOnOrdinaryFavorites() {
        val prefs = MemoryPreferences()
        val settings = Settings(prefs)
        val favorites = Favorites(prefs)
        val ordinary = Space("work", "Work", Profile.Named("work", "Work"))
        favorites.restore(emptyList())
        assertEquals(listOf(listOf(HomeTile.Add)), homeRows(ordinary, settings, favorites))
        val first = Favorite("https://z.example", "Z", folder = "Saved", home = false, later = true)
        val second = Favorite("https://a.example", "A")
        favorites.restore(listOf(first, Favorite("https://hidden.example", "Hidden", home = false), second))
        favorites.addShortcut(Favorite(first.url, "New title"))
        settings.homeActions = setOf(HomeAction.PrivateTab, HomeAction.History)
        val sites = listOf(HomeTile.Site(first.copy(title = "New title", home = true)), HomeTile.Site(second))
        val actions = listOf(HomeTile.Action(HomeAction.History), HomeTile.Action(HomeAction.PrivateTab))
        val expected = listOf(sites + actions, listOf(HomeTile.Add))
        assertEquals(expected, homeRows(ordinary, settings, favorites))
        assertTrue(homeRows(Space.PRIVATE, settings, favorites).isEmpty())
        settings.useBlankHome()
        assertTrue(homeRows(ordinary, settings, favorites).isEmpty())
        settings.homeFavorites = true
        assertEquals(expected, homeRows(ordinary, settings, favorites))
    }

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
