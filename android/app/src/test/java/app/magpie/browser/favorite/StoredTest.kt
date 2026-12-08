package app.magpie.browser.favorite

import org.junit.Assert.assertEquals
import org.junit.Test

class StoredTest {
    @Test
    fun seedsYouTubeAndMagpieWhenNothingWasEverSaved() {
        val seeded = listOf(
            Favorite("https://www.youtube.com", "YouTube"),
            Favorite("https://github.com/vaakx-dev/magpie", "Magpie"),
        )
        assertEquals(seeded, stored(null))
    }

    @Test
    fun keepsSavedFavoritesEvenWhenEmpty() {
        assertEquals(emptyList<Favorite>(), stored("[]"))
        assertEquals(listOf(Favorite("https://example.com", "Example")), stored("""[{"url":"https://example.com","title":"Example"}]"""))
    }

    @Test
    fun roundTripsBookmarkFoldersAndFolderOperations() {
        val prefs = app.magpie.browser.settings.MemoryPreferences()
        val favorites = Favorites(prefs)
        favorites.restore(
            listOf(
                Favorite("https://a.example", "A", "Work"),
                Favorite("https://b.example", "B", "Reading"),
                Favorite("https://c.example", "C"),
            ),
        )
        assertEquals(listOf("Reading", "Work"), favorites.folders)
        assertEquals(listOf("A"), favorites.inFolder("Work").map(Favorite::title))

        favorites.renameFolder("Work", "Projects")
        assertEquals(listOf("Projects", "Reading"), favorites.folders)
        assertEquals(listOf("A"), favorites.inFolder("Projects").map(Favorite::title))

        favorites.deleteFolder("Reading")
        assertEquals(listOf("Projects"), favorites.folders)
        assertEquals(listOf("B", "C"), favorites.inFolder("").map(Favorite::title))

        val reloaded = Favorites(prefs)
        assertEquals(favorites.list.toList(), reloaded.list.toList())
    }

    @Test
    fun persistsEmptyBookmarkFoldersAcrossRestartsAndRenames() {
        val prefs = app.magpie.browser.settings.MemoryPreferences()
        val favorites = Favorites(prefs)
        favorites.createFolder("Research")
        favorites.createFolder("Later")

        assertEquals(listOf("Later", "Research"), Favorites(prefs).folders)

        favorites.renameFolder("Later", "Reading")
        assertEquals(listOf("Reading", "Research"), Favorites(prefs).folders)

        favorites.deleteFolder("Research")
        assertEquals(listOf("Reading"), Favorites(prefs).folders)
    }
}
