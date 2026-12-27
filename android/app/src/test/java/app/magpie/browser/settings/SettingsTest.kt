package app.magpie.browser.settings

import app.magpie.browser.privacy.Privacy
import app.magpie.browser.privacy.ReferrerPolicy
import app.magpie.browser.privacy.TrackingProtection
import app.magpie.browser.site.Site
import app.magpie.browser.storage.Retention
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SettingsTest {
    @Test
    fun quickSheetRequiresOptInAndRemembersBothChoices() {
        val preferences = MemoryPreferences()
        val settings = Settings(preferences)
        assertFalse(settings.quickSheet)
        settings.quickSheet = true
        val restarted = Settings(preferences)
        assertTrue(restarted.quickSheet)
        restarted.quickSheet = false
        assertFalse(Settings(preferences).quickSheet)
    }

    @Test
    fun privacyChoicesSurviveARestart() {
        val preferences = MemoryPreferences()
        val chosen = Privacy(
            adBlock = false,
            stripTracking = false,
            trackingLevel = TrackingProtection.Strict,
            referrerPolicy = ReferrerPolicy.StripCrossOrigin,
            httpsOnly = true,
            globalPrivacyControl = false,
            clearOnExit = true,
            customRules = listOf("||tracker.example^", "news.example##.promo"),
        ).toggle(Site("news.example"), Retention.Disk).toggle(Site("shop.example"), Retention.Disk)
        Settings(preferences).privacy = chosen
        assertEquals(chosen, Settings(preferences).privacy)
    }

    @Test
    fun choicesMadeInPrivateTabsApplyThereButAreNeverSaved() {
        val preferences = MemoryPreferences()
        val docs = Site("docs.example")
        val news = Site("news.example")
        val settings = Settings(preferences)
        settings.forceDark = settings.forceDark.toggle(docs, Retention.Memory)
        settings.privacy = settings.privacy.toggle(news, Retention.Memory)

        assertTrue(settings.forceDark.on(docs, Retention.Memory))
        assertFalse(settings.privacy.blocksAdsOn(news, Retention.Memory))
        assertFalse(settings.forceDark.on(docs, Retention.Disk))
        assertTrue(settings.privacy.blocksAdsOn(news, Retention.Disk))

        val stored = preferences.all.toString()
        assertFalse(stored.contains(docs.name))
        assertFalse(stored.contains(news.name))
        val restarted = Settings(preferences)
        assertFalse(restarted.forceDark.on(docs, Retention.Memory))
        assertTrue(restarted.privacy.blocksAdsOn(news, Retention.Memory))
    }

    @Test
    fun restoringABackupReloadsPrivacyAndPerSiteChoices() {
        val source = Settings(MemoryPreferences())
        source.privacy = Privacy(httpsOnly = true, clearOnExit = true).toggle(Site("news.example"), Retention.Disk)
        source.forceDark = source.forceDark.toggle(Site("docs.example"), Retention.Disk)
        val target = Settings(MemoryPreferences())
        target.restore(source.saved())
        assertEquals(source.privacy, target.privacy)
        assertEquals(source.forceDark, target.forceDark)
    }

    @Test
    fun addressBarStartsAtTheBottomAndKeepsItsPlaceAcrossRestartsAndBackups() {
        val preferences = MemoryPreferences()
        assertEquals(Edge.Bottom, Settings(preferences).addressBar)

        Settings(preferences).addressBar = Edge.Top
        val restarted = Settings(preferences)
        val restored = Settings(MemoryPreferences()).apply { restore(restarted.saved()) }

        assertEquals(Edge.Top, restarted.addressBar)
        assertEquals(Edge.Top, restored.addressBar)
    }

    @Test
    fun shakeToReportAndDiagnosticsRememberChoicesAcrossRestarts() {
        val preferences = MemoryPreferences()
        val initial = Settings(preferences)
        assertTrue(initial.shakeToReport)
        assertFalse(initial.reportDiagnostics)

        initial.shakeToReport = false
        initial.reportDiagnostics = true

        val restarted = Settings(preferences)
        assertFalse(restarted.shakeToReport)
        assertTrue(restarted.reportDiagnostics)
    }

    @Test
    fun readerModeFontAndSizeSurviveRestartAndBackupRestore() {
        val preferences = MemoryPreferences()
        val settings = Settings(preferences)
        assertEquals(ReaderFont.Serif, settings.readerFont)
        assertEquals(ReaderSize.Medium, settings.readerSize)

        settings.readerFont = ReaderFont.Mono
        settings.readerSize = ReaderSize.Large

        val restarted = Settings(preferences)
        assertEquals(ReaderFont.Mono, restarted.readerFont)
        assertEquals(ReaderSize.Large, restarted.readerSize)

        val restored = Settings(MemoryPreferences()).apply { restore(restarted.saved()) }
        assertEquals(ReaderFont.Mono, restored.readerFont)
        assertEquals(ReaderSize.Large, restored.readerSize)
    }

    @Test
    fun searchSuggestionsSurviveRestartAndBackupRestore() {
        val preferences = MemoryPreferences()
        val settings = Settings(preferences)
        assertTrue(settings.searchSuggestions)

        settings.searchSuggestions = false

        val restarted = Settings(preferences)
        assertFalse(restarted.searchSuggestions)

        val restored = Settings(MemoryPreferences()).apply { restore(restarted.saved()) }
        assertFalse(restored.searchSuggestions)
    }

    @Test
    fun menuStyleDefaultsToSheetAndSurvivesRestartAndBackupRestore() {
        val preferences = MemoryPreferences()
        val settings = Settings(preferences)
        assertEquals(MenuStyle.Sheet, settings.menuStyle)

        settings.menuStyle = MenuStyle.Popup

        val restarted = Settings(preferences)
        assertEquals(MenuStyle.Popup, restarted.menuStyle)

        val restored = Settings(MemoryPreferences()).apply { restore(restarted.saved()) }
        assertEquals(MenuStyle.Popup, restored.menuStyle)
    }
}
