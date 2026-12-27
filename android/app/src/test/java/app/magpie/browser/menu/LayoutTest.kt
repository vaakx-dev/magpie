package app.magpie.browser.menu

import app.magpie.browser.favorite.Destination
import app.magpie.browser.favorite.Favorites
import app.magpie.browser.menu.Command.*
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MemoryPreferences
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.settings.MenuStyle
import app.magpie.browser.settings.Settings as BrowserSettings
import app.magpie.browser.settings.decodeLayout
import app.magpie.browser.settings.encode
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class LayoutTest {
    private val standard = preset(Preset.Magpie)

    @Test
    fun movingBetweenAllSurfacesKeepsOneOccurrenceAndHonorsQuickLimits() {
        val pinned = requireNotNull(standard.move(Reader, Surface.QuickBar, 1, 400))
        assertEquals(listOf(Back, Reader, Forward, Save, Share), pinned.quick)
        assertFalse(Reader in pinned.body)
        val bar = requireNotNull(pinned.move(Reader, Surface.Toolbar, 0, 400))
        assertEquals(standard.quick, bar.quick)
        assertEquals(Reader, bar.taps.first())
        val returned = requireNotNull(bar.move(Reader, Surface.MenuSheet, 0, 400))
        assertEquals(standard.bar, returned.bar)
        assertEquals(listOf(Reader) + (standard.body - Reader), returned.body)
        assertNull(preset(Preset.Minimal).move(Save, Surface.MenuSheet, 0, 400))
        assertNull(preset(Preset.Power).move(Desktop, Surface.QuickBar, 0, 400))
    }

    @Test
    fun removingOptionalButtonsReclaimsAllSpaceExceptMenuAndRetainsTabs() {
        val noReload = requireNotNull(standard.move(Reload, Surface.MenuSheet, 0, 400))
        val minimal = requireNotNull(noReload.move(Tabs, Surface.MenuSheet, 0, 400))
        assertEquals(listOf(Address, Menu), minimal.taps)
        assertEquals(Tabs, minimal.body.first())
        assertNull(minimal.move(Menu, Surface.MenuSheet, 0, 400))
        assertNull(minimal.move(Address, Surface.QuickBar, 0, 400))
        assertNull(minimal.bind(Menu, Binding.Tap, Pin))
        assertEquals(Band.Customize, minimal.bands(400, 3).last())
    }

    @Test
    fun narrowWindowOverflowsButtonsWithoutRewritingSavedOrder() {
        assertEquals(listOf(Address, Reload, Menu), standard.visible(311).map(Button::tap))
        assertEquals(standard.bar, standard.visible(312))
        assertNull(standard.move(Reader, Surface.Toolbar, 0, 359))
        assertNotNull(standard.move(Reader, Surface.Toolbar, 0, 360))
        val menu = standard.bands(260, 2).filterIsInstance<Band.Actions>().flatMap { it.items }
        assertEquals(listOf(Reload, Tabs) + standard.body, menu)
        assertEquals(standard.bar, standard.copy(placement = Placement.Split).visible(260))
    }

    @Test
    fun compactGridAndListReadIdenticalOrderAndNeverTileInlineControls() {
        val reordered = requireNotNull(standard.move(Dark, Surface.MenuSheet, 0, 400))
        for (presentation in Presentation.entries) {
            val bands = reordered.copy(presentation = presentation).bands(400, 3)
            val rows = bands.filterIsInstance<Band.Actions>()
            assertEquals(reordered.body, rows.flatMap { it.items })
            assertEquals(Dark, rows.first().items.first())
            assertEquals(if (presentation == Presentation.Grid) 3 else 1, rows.first().items.size)
            assertTrue(rows.all { it.tiles == (presentation == Presentation.Grid) })
            assertEquals(listOf(Band.Library, Band.TextSize, Band.Receipt, Band.Quick, Band.Customize), bands.filterNot { it is Band.Actions })
        }
    }

    @Test
    fun conflictsAreLocalToOneButtonAndSwapsCheckBothEnds() {
        val held = requireNotNull(standard.bind(Reload, Binding.Hold, Reader))
        assertNull(held.bind(Reload, Binding.Inward, Reader))
        assertNull(held.bind(Reload, Binding.Tap, Reader))
        assertNull(held.bind(Tabs, Binding.Hold, Tabs))
        assertNotNull(held.bind(Menu, Binding.Hold, Reader))
        val conflict = requireNotNull(held.bind(Tabs, Binding.Hold, Reload))
        assertNull(conflict.bind(Reload, Binding.Tap, Tabs))
        val swap = requireNotNull(held.bind(Reload, Binding.Tap, Save))
        assertEquals(Button(Save, Reader), swap.bar[1])
        assertEquals(Reload, swap.quick[2])
        assertEquals(standard, held.bind(Reload, Binding.Hold, null))
    }

    @Test
    fun inwardUsesButtonEdgeAndRejectsOutwardShortOrMostlyHorizontalDrags() {
        for (placement in Placement.entries) {
            val edge = placement.buttons
            val y = if (placement == Placement.Top) 32f else -32f
            assertTrue(inward(edge, 0f, y, 32f))
            assertFalse(inward(edge, 0f, -y, 32f))
            assertFalse(inward(edge, 0f, y / 2, 32f))
            assertFalse(inward(edge, 40f, y, 32f))
        }
    }

    @Test
    fun presetsAndCustomBindingsSurviveRestartAndBackup() {
        val preferences = MemoryPreferences()
        val settings = BrowserSettings(preferences)
        val custom = requireNotNull(standard.bind(Menu, Binding.Inward, Reader)).copy(
            style = MenuStyle.Popup, fullPath = true, placement = Placement.Split, bar =
                requireNotNull(standard.bind(Menu, Binding.Inward, Reader)).bar.reversed(),
        )
        for (layout in Preset.entries.map(::preset) + custom) {
            settings.layout = layout
            val restarted = BrowserSettings(preferences)
            assertEquals(layout, restarted.layout)
            val restored = BrowserSettings(MemoryPreferences()).apply { restore(restarted.saved()) }
            assertEquals(layout, restored.layout)
        }
    }

    @Test
    fun legacySettingsPreserveReachAndInvalidLayoutsCannotHideMenu() {
        val preferences = MemoryPreferences()
        preferences.edit().putString("menu_side", "Left").putString("address_bar", "Top").putString("menu_style", "Popup").apply()
        val settings = BrowserSettings(preferences)
        assertEquals(MenuSide.Left, settings.menuSide)
        assertEquals(Edge.Top, settings.addressBar)
        assertEquals(MenuStyle.Popup, settings.menuStyle)
        val broken = JSONObject(standard.encode())
        broken.getJSONArray("bar").getJSONObject(3).put("tap", "tabs")
        assertNull(decodeLayout(broken.toString()))
        assertNull(decodeLayout("{"))
        assertNull(decodeLayout(JSONObject(standard.encode()).put("version", 2).toString()))
    }

    @Test
    fun addingShortcutForPlayLaterPageShowsItOnHomeWithoutLosingItsFolder() {
        val preferences = MemoryPreferences()
        val favorites = Favorites(preferences)
        val url = "https://example.org/watch"
        favorites.add(url, "Video", Destination.Later)
        val item = favorites.list.single { it.url == url }
        favorites.replace(item, item.copy(folder = "Film"))
        favorites.addShortcut(app.magpie.browser.favorite.Favorite(url, "Cinema"))
        assertEquals(item.copy(title = "Cinema", folder = "Film", home = true), Favorites(preferences).list.single { it.url == url })
    }

    @Test
    fun addingExistingBookmarkToPlayLaterAndFavoritesKeepsItsFolderAndTitle() {
        val preferences = MemoryPreferences()
        val favorites = Favorites(preferences)
        val url = "https://example.org/article"
        favorites.add(url, "Article", Destination.Bookmark)
        val item = favorites.list.single { it.url == url }
        assertFalse(item.home)
        favorites.replace(item, item.copy(folder = "News"))
        favorites.add(url, "Updated", Destination.Later)
        favorites.add(url, "Updated", Destination.Home)
        assertEquals(item.copy(folder = "News", home = true, later = true), Favorites(preferences).list.single { it.url == url })
    }
}
