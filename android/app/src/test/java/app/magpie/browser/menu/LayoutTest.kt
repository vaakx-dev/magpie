package app.magpie.browser.menu

import app.magpie.browser.browser.Step
import app.magpie.browser.browser.Zoom
import app.magpie.browser.site.Site
import app.magpie.browser.storage.Retention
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
    fun floatingBarDefaultsToDockedAndSurvivesRestartAndLegacyLayouts() {
        val prefs = MemoryPreferences()
        val old = JSONObject(standard.encode()).apply { remove("floatingBar") }
        prefs.edit().putString("browser_layout", old.toString()).apply()
        val settings = BrowserSettings(prefs)
        assertFalse(settings.floatingBar)
        settings.floatingBar = true
        val reopened = BrowserSettings(prefs)
        assertEquals(standard.copy(floatingBar = true), reopened.layout)
        reopened.floatingBar = false
        assertEquals(standard, BrowserSettings(prefs).layout)
    }

    @Test
    fun paletteMovesAcrossAllV2SurfacesAndProtectsFixedActionsAndFullRows() {
        val bar = preset(Preset.Magpie).copy(floatingBar = true)
        assertEquals(listOf(2, 3, 4), listOf(320, 360, 412).map { bar.capacity(it) })
        assertNull(bar.move(Back, Surface.Toolbar, bar.insertion, 360))
        assertNull(bar.move(Back, Surface.Toolbar, bar.insertion, 400, privateMode = true))
        val added = requireNotNull(bar.move(Back, Surface.Toolbar, bar.insertion, 412))
        assertEquals(listOf(Address, NewTab, Tabs, Back, Menu), added.taps)
        assertFalse(Back in added.available)
        assertFalse(Back in added.quick)
        assertNull(added.move(Reader, Surface.Toolbar, 0, 1024))
        val index = requireNotNull(added.destination(Tabs, Back, true))
        val reordered = requireNotNull(added.move(Tabs, Surface.Toolbar, index, 320))
        assertEquals(Button(Tabs, inward = Private), reordered.bar[3])
        val removed = requireNotNull(reordered.move(Back, Surface.MenuSheet, 0, 320))
        assertEquals(1, removed.available.count { it == Back })
        assertEquals(bar.bar, removed.bar)
        val unplacedReader = requireNotNull(bar.remove(Reader))
        val fromUnplaced = requireNotNull(unplacedReader.move(Reader, Surface.Toolbar, unplacedReader.insertion, 412))
        assertTrue(Reader in fromUnplaced.taps)
        val reset = fromUnplaced.copy(bar = fromUnplaced.bar.reversed()).resetToolbar()
        assertEquals(preset(Preset.Magpie).bar.reversed(), reset.bar)
        assertTrue(reset.floatingBar)
        assertTrue(Reader in reset.body)
        for (fixed in listOf(Address, Menu)) {
            assertFalse(fixed in removed.available)
            assertNull(removed.move(fixed, Surface.MenuSheet, 0, 412))
            assertTrue(removed.visible(180).any { it.tap == fixed })
        }
    }

    @Test
    fun sectionDropAxisMatchesPresentation() {
        for (surface in listOf(Surface.QuickBar, Surface.Tools, Surface.MenuSheet)) {
            assertTrue(isVerticalSection(Presentation.List, surface))
            assertFalse(isVerticalSection(Presentation.Grid, surface))
        }
        assertFalse(isVerticalSection(Presentation.Sheet, Surface.QuickBar))
        assertFalse(isVerticalSection(Presentation.Sheet, Surface.Tools))
        assertTrue(isVerticalSection(Presentation.Sheet, Surface.MenuSheet))
    }

    @Test
    fun defaultCardPacksTheStepperWithoutSplittingAndKeepsTheFiveRowsFirst() {
        assertEquals(listOf(Pin, Hide, Dark, Desktop, Save), standard.quick.pack(5).first())
        assertEquals(listOf(Back, Forward, Reload, CopyUrl, Private), standard.quick.pack(5).last())
        assertEquals(listOf(TextSize, Reader, Lock, Print), standard.tools.pack(6).single())
        assertEquals(listOf(listOf(TextSize), listOf(Reader, Lock, Print)), standard.tools.pack(3))
        assertEquals(listOf(AddPage, Find, Share, Website, Settings), standard.body.take(5))
        assertFalse(OpenApp in standard.body.visible(null, false))
        assertTrue(OpenApp in standard.body.visible(null, true))
        for (presentation in Presentation.entries) {
            val reordered = requireNotNull(standard.move(Dark, Surface.MenuSheet, 0, 400)).copy(presentation = presentation)
            assertEquals(Dark, reordered.body.first())
            assertEquals(reordered.body, reordered.body.pack(4, presentation == Presentation.Grid).flatten())
        }
    }

    @Test
    fun movingBetweenAllSurfacesKeepsOneOccurrenceAndUndoRestoresBindings() {
        val editor = MenuEditor(standard).apply { width = 400 }
        assertEquals(listOf(Tabs, NewTab), editor.layout.palette)
        editor.place(Tabs, Surface.Tools, Reader)
        assertFalse(Tabs in editor.layout.taps)
        assertEquals(listOf(TextSize, Tabs, Reader, Lock, Print), editor.layout.tools)
        editor.restore()
        assertEquals(Button(Tabs, inward = Private), editor.layout.bar[2])
        for (surface in listOf(Surface.QuickBar, Surface.Toolbar, Surface.MenuSheet, Surface.Tools)) {
            editor.place(Reader, surface)
            assertEquals(Reader, editor.layout.items(surface).last())
            assertEquals(1, Surface.entries.flatMap(editor.layout::items).count { it == Reader })
        }
        editor.change(editor.layout.remove(Reader))
        assertEquals(listOf(Reader), editor.layout.unplaced)
        editor.place(Reader, Surface.QuickBar, Pin)
        assertEquals(Reader, editor.layout.quick.first())
        assertFalse(Reader in editor.layout.palette)
        assertNull(editor.layout.move(Reader, Surface.Tools, 50, 400))
    }

    @Test
    fun mandatoryChromeAndHeaderSurviveEmptySectionsAndInvalidDocuments() {
        val compact = standard.copy(quick = emptyList(), tools = emptyList(), body = listOf(Settings))
        assertEquals(compact, decodeLayout(compact.encode()))
        for (action in listOf(Menu, Address, Tabs, Settings)) {
            assertNull(compact.remove(action))
            val broken = JSONObject(compact.encode())
            if (action == Settings) broken.getJSONArray("body").remove(0)
            else broken.getJSONArray("bar").remove(compact.taps.indexOf(action))
            assertNull(decodeLayout(broken.toString()))
        }
        assertFalse(Command.entries.any { it.id == "customize" })
        assertNull(decodeLayout(JSONObject(compact.encode()).put("body", org.json.JSONArray(listOf("settings", "customize"))).toString()))
        val single = requireNotNull(compact.move(NewTab, Surface.MenuSheet, 0, 400))
        val minimal = requireNotNull(single.move(Tabs, Surface.MenuSheet, 0, 400))
        assertEquals(listOf(Address, Menu), minimal.taps)
        assertEquals(Tabs, minimal.body.first())
        assertNull(minimal.move(Menu, Surface.MenuSheet, 0, 400))
        assertNull(minimal.move(Address, Surface.QuickBar, 0, 400))
        assertNull(minimal.bind(Menu, Binding.Tap, Pin))
        assertNull(compact.bind(Tabs, Binding.Tap, Pin))
    }

    @Test
    fun narrowWindowOverflowsButtonsWithoutRewritingSavedOrder() {
        assertEquals(listOf(Address, Tabs, Menu), standard.visible(311).map(Button::tap))
        assertEquals(standard.bar, standard.visible(312))
        assertNull(standard.move(Reader, Surface.Toolbar, 0, 359))
        assertNotNull(standard.move(Reader, Surface.Toolbar, 0, 360))
        assertEquals(listOf(NewTab, Tabs), standard.overflow(260))
        assertEquals(standard.bar, standard.copy(placement = Placement.Split).visible(260))
    }

    @Test
    fun versionOneMigratesOnceAndPreservesToolbarGesturesAndOrder() {
        val original = Layout(listOf(Button(Address), Button(Reload), Button(Tabs, NewTab, Private), Button(Menu)),
            listOf(Back, Forward, Save, Share), listOf(CopyUrl, NewTab, Private, Pin, Reader, Dark, Desktop, Find, Print, Passwords, Settings, Close),
            presentation = Presentation.List, floatingBar = true)
        val legacy = JSONObject(original.encode()).put("version", 1).apply { remove("tools") }
        val migrated = requireNotNull(decodeLayout(legacy.toString()))
        assertEquals(original.bar, migrated.bar)
        assertEquals(original.quick, migrated.quick)
        assertEquals(original.body, migrated.body.take(original.body.size))
        assertEquals(listOf(TextSize, Lock), migrated.tools)
        assertTrue(migrated.floatingBar)
        assertEquals(migrated, decodeLayout(migrated.encode()))
    }

    @Test
    fun conflictsAreLocalToOneButtonAndSwapsCheckBothEnds() {
        val held = requireNotNull(standard.bind(NewTab, Binding.Hold, Reader))
        assertNull(held.bind(NewTab, Binding.Inward, Reader))
        assertNull(held.bind(NewTab, Binding.Tap, Reader))
        assertNull(held.bind(Tabs, Binding.Hold, Tabs))
        assertNotNull(held.bind(Menu, Binding.Hold, Reader))
        val conflict = requireNotNull(held.bind(Tabs, Binding.Hold, NewTab))
        assertNull(conflict.bind(NewTab, Binding.Tap, Tabs))
        val swap = requireNotNull(held.bind(NewTab, Binding.Tap, Save))
        assertEquals(Button(Save, Reader), swap.bar[1])
        assertEquals(NewTab, swap.quick[4])
        assertEquals(standard, held.bind(NewTab, Binding.Hold, null))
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
            style = MenuStyle.Popup, fullPath = true, floatingBar = true, placement = Placement.Split, bar =
                requireNotNull(standard.bind(Menu, Binding.Inward, Reader)).bar.reversed(),
        )
        for (layout in Preset.entries.map(::preset) + custom) {
            assertTrue(settings.saveLayout(layout))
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
        assertNull(decodeLayout(JSONObject(standard.encode()).put("version", 3).toString()))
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

    @Test
    fun zoomStepsAndFavoriteUndoLeaveTheActiveSiteOverrideAlone() {
        val preferences = MemoryPreferences()
        val settings = BrowserSettings(preferences)
        val favorites = Favorites(preferences)
        val site = Site("example.org")
        val url = "https://example.org/article"
        settings.forceDark = settings.forceDark.toggle(site, Retention.Disk)
        favorites.add(url, "Article", Destination.Later)
        val original = favorites.list.toList()
        val undo = requireNotNull(favorites.toggle(url, "Article"))
        assertFalse(favorites.contains(url))
        var zoom = Zoom.DEFAULT
        repeat(11) { zoom = zoom.step(Step.In) }
        assertEquals(200, zoom.percent)
        assertEquals(190, zoom.step(Step.Out).percent)
        repeat(16) { zoom = zoom.step(Step.Out) }
        assertEquals(50, zoom.percent)
        assertEquals(100, zoom.step(Step.Reset).percent)
        undo()
        assertEquals(original, Favorites(preferences).list.toList())
        assertTrue(settings.forceDark.on(site, Retention.Disk))
    }

    @Test
    fun matchingPresetTracksActiveLayoutRegardlessOfFloatingBar() {
        for (candidate in Preset.entries) {
            assertEquals(candidate, preset(candidate).matchingPreset())
            assertEquals(candidate, preset(candidate).copy(floatingBar = true).matchingPreset())
        }
        assertNull(standard.copy(presentation = Presentation.Grid).matchingPreset())
        assertNull(requireNotNull(standard.move(Reader, Surface.QuickBar, 0, 400)).matchingPreset())
        assertNull(requireNotNull(standard.remove(Reader)).matchingPreset())
    }

    @Test
    fun everyCommandUsesDistinctIcon() {
        val grouped = Command.entries.groupBy(Command::icon)
        val duplicates = grouped.filterValues { it.size > 1 }.values.toList()
        assertEquals(emptyList<List<Command>>(), duplicates)
    }

    @Test
    fun menuHeaderHostUsesActiveSiteOrCleanFallback() {
        assertEquals("example.com", menuHeaderHost("https://www.example.com/guide", ordinary = true))
        assertEquals("New tab", menuHeaderHost(null, ordinary = true))
        assertEquals("New tab", menuHeaderHost("about:blank", ordinary = true))
        assertEquals("Private", menuHeaderHost("https://example.com", ordinary = false))
    }
}
