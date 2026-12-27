package app.magpie.browser.blueprint

import app.magpie.browser.favicon.Origin
import app.magpie.browser.menu.Command
import app.magpie.browser.menu.Preset
import app.magpie.browser.menu.preset
import app.magpie.browser.privacy.ShieldPreset
import app.magpie.browser.privacy.TrackingProtection
import app.magpie.browser.settings.HomeAction
import app.magpie.browser.settings.MemoryPreferences
import app.magpie.browser.settings.MenuStyle
import app.magpie.browser.settings.Search
import app.magpie.browser.settings.SearchEngine
import app.magpie.browser.settings.Settings
import app.magpie.browser.settings.ThemeMode
import app.magpie.browser.site.Site
import app.magpie.browser.storage.Retention
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class BlueprintTest {
    private val source = Settings(MemoryPreferences()).apply {
        layout = preset(Preset.Power).copy(fullPath = true, style = MenuStyle.Popup)
        floatingBar = true
        theme = ThemeMode.Dark
        forceDark = forceDark.copy(enabled = true)
        search = Search(SearchEngine.Brave)
        homeFavorites = false
        homeRecent = true
        homeActions = setOf(HomeAction.Downloads)
        privacy = privacy.withPreset(ShieldPreset.Aggressive)
    }

    @Test
    fun previewAndUndoRestoreCustomSearchAndNonPresetProtectionWithoutTouchingExceptions() {
        val preferences = MemoryPreferences()
        val target = Settings(preferences).apply {
            quickSheet = true
            search = Search(SearchEngine.Custom, "https://local.example/?q=%s")
            privacy = privacy.copy(adBlock = false, trackingLevel = TrackingProtection.Strict, cookieBanners = true)
                .toggle(Site("local.example"), Retention.Disk)
        }
        val original = Customization(target)
        val expected = Customization(source)
        val preview = decode(expected.encode().byteInputStream(), original)
        assertEquals(original, Customization(target))
        assertEquals(expected, preview)
        assertTrue(preview.changes(original).contains("Aggressive"))
        preview.applyTo(target)
        assertEquals(expected, Customization(Settings(preferences)))
        assertTrue(Settings(preferences).quickSheet)
        assertTrue(target.privacy.paused(Site("local.example"), Retention.Disk))
        original.applyTo(target)
        val reopened = Settings(preferences)
        assertEquals(original, Customization(reopened))
        assertTrue(reopened.quickSheet)
        assertEquals("https://local.example/?q=test", reopened.search.url("test"))
    }

    @Test
    fun onlyCatalogChoicesSurviveProjection() {
        source.search = Search(SearchEngine.Custom, "https://canary.example/%s")
        source.privacy = source.privacy.addCustomRule("canary").withBanners(Origin("https://canary.example"), Retention.Disk, false)
        source.forceDark = source.forceDark.toggle(Site("canary.example"), Retention.Memory)
        source.neverSaveSites = setOf("canary")
        val json = Customization(source).encode()
        val values = JSONObject(json).getJSONObject("values")
        assertTrue(values.getBoolean("android.floating_bar"))
        assertEquals(2, values.getInt("android.layout_version"))
        assertFalse(json.contains("canary"))
        val document = JSONObject(json)
        document.getJSONObject("slots").getJSONObject("android.address").put("url", "canary")
        document.getJSONObject("values").put("appearance.theme", "canary").put("passwords", "canary")
        document.put("tabs", "canary").put("cookies", "canary").put("history", "canary").put("bookmarks", "canary")
        val previous = Customization(Settings(MemoryPreferences()))
        val imported = decode(document.toString().byteInputStream(), previous)
        assertEquals(previous.theme, imported.theme)
        assertEquals(previous.search, imported.search)
        assertEquals(source.layout, imported.layout)
        assertFalse(imported.encode().contains("canary"))
    }

    @Test
    fun acceptsPartialEngineBlueprintAndRejectsAmbiguousOrCorruptFiles() {
        val base = Customization(source)
        val valid = """{"kind":"magpie.blueprint","schema_version":1,"values":{"appearance.theme":"light"}}"""
        assertEquals(base.copy(theme = ThemeMode.Light), decode(valid.byteInputStream(), base))
        for (bad in listOf(
            valid.dropLast(1), valid + "{}", valid.replace("1", "2"), valid.replace("1", "\"1\""),
            valid.replace("blueprint", "backup"), valid.replace("1", "1,\"schema_version\":1"),
            valid.replace("\"kind\"", "kind"), valid.replace("1", "1.0"), "[".repeat(10000),
            valid + " ".repeat(300000), Customization(source).encode().replace("android.address", "unknown"),
        )) assertThrows(Exception::class.java) { decode(bad.byteInputStream(), base) }
    }

    @Test
    fun toolsAndUnplacedActionsRoundTripButProtectedPlacementsCannotDisappear() {
        val base = Customization(source)
        val layout = requireNotNull(base.layout.remove(Command.Reader))
        val custom = base.copy(layout = layout)
        assertEquals(layout, decode(custom.encode().byteInputStream(), base).layout)
        for (id in listOf("tabs", "menu", "settings", "address")) {
            val document = JSONObject(custom.encode())
            val slots = document.getJSONObject("slots")
            val removed = slots.getJSONObject("android.$id")
            for (key in slots.keys()) {
                val item = slots.getJSONObject(key)
                if (item.optString("after") == "android.$id") item.put("after", removed.get("after"))
            }
            slots.remove("android.$id")
            assertTrue(runCatching { decode(document.toString().byteInputStream(), base) }.isFailure)
        }
    }
}
