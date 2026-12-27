package app.magpie.browser.privacy

import app.magpie.browser.favicon.Origin
import app.magpie.browser.settings.MemoryPreferences
import app.magpie.browser.settings.Settings
import app.magpie.browser.site.Site
import app.magpie.browser.storage.Retention.Disk
import app.magpie.browser.storage.Retention.Memory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class BannersTest {
    private val origin = Origin("https://news.example")

    @Test
    fun aggressiveHidesBothCategoriesAndPauseWinsOverOverrides() {
        val aggressive = Privacy().withPreset(ShieldPreset.Aggressive)
        assertEquals(listOf("banners", "annoyances"), aggressive.cosmetics(origin, Disk))
        assertEquals(listOf("annoyances"), aggressive.copy(cookieBanners = false).cosmetics(origin, Disk))
        for (preset in listOf(ShieldPreset.Off, ShieldPreset.Light, ShieldPreset.Strong)) {
            assertTrue(aggressive.withPreset(preset).cosmetics(origin, Disk).isEmpty())
        }
        val enabled = Privacy().withBanners(origin, Disk, true)
        assertEquals(listOf("banners"), enabled.cosmetics(origin, Disk))
        assertTrue(enabled.withPreset(ShieldPreset.Off).cosmetics(origin, Disk).isEmpty())
        assertTrue(enabled.toggle(Site("news.example"), Disk).cosmetics(origin, Disk).isEmpty())
    }

    @Test
    fun exceptionsDistinguishSchemePortAndPrivateSession() {
        val preferences = MemoryPreferences()
        val settings = Settings(preferences)
        val other = Origin("https://news.example:8443")
        settings.privacy = Privacy().withBanners(origin, Disk, true).withBanners(origin, Memory, false).withBanners(other, Memory, true)
        assertTrue(settings.privacy.cosmetics(origin, Memory).isEmpty())
        assertEquals(listOf("banners"), settings.privacy.cosmetics(other, Memory))
        assertFalse(preferences.all.toString().contains("8443"))
        settings.forgetPrivateChoices()
        assertEquals(listOf("banners"), settings.privacy.cosmetics(origin, Memory))
        val reopened = Settings(preferences).privacy
        val canonical = requireNotNull(Origin.of("https://NEWS.example:443/article"))
        assertEquals(listOf("banners"), reopened.cosmetics(canonical, Disk))
        assertTrue(reopened.cosmetics(other, Disk).isEmpty())
        assertTrue(reopened.cosmetics(Origin("http://news.example"), Disk).isEmpty())
    }
}
