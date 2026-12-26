package app.magpie.browser.privacy

import app.magpie.browser.site.Site
import app.magpie.browser.storage.Retention
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ShieldPresetTest {
    @Test
    fun presetsPreserveExceptionsAndIndependentPrivacyChoices() {
        val paused = Site("example.org")
        val original = Privacy(httpsOnly = true, customRules = listOf("##.banner")).toggle(paused, Retention.Disk)
        val off = original.withPreset(ShieldPreset.Off)
        assertFalse(off.adBlock || off.trackingProtection)
        val light = off.withPreset(ShieldPreset.Light)
        assertTrue(light.adBlock && !light.trackingProtection)
        assertEquals(ShieldPreset.Strong, original.preset)
        val strict = light.withPreset(ShieldPreset.Aggressive)
        assertEquals(TrackingProtection.Strict, strict.trackingLevel)
        assertFalse(strict.blocksAdsOn(paused, Retention.Disk))
        assertEquals(original, strict.withPreset(ShieldPreset.Strong))
        assertNull(strict.copy(adBlock = false).preset)
    }
}
