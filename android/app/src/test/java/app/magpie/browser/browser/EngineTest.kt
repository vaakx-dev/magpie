package app.magpie.browser.browser

import app.magpie.browser.privacy.Privacy
import app.magpie.browser.settings.MemoryPreferences
import app.magpie.browser.settings.Settings
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.mozilla.geckoview.ContentBlocking

class EngineTest {
    @Test
    fun trackingProtectionUsesStandardEtpWithBaselineExceptionsSoCaptchasWork() {
        val privacy = Privacy(trackingProtection = true)
        val tracking = antiTracking(privacy)
        assertEquals(ContentBlocking.EtpLevel.DEFAULT, protectionLevel(privacy))
        assertTrue(allowBaselineExceptions(privacy))
        assertTrue(tracking and ContentBlocking.AntiTracking.DEFAULT == ContentBlocking.AntiTracking.DEFAULT)
        assertTrue(tracking and ContentBlocking.AntiTracking.CRYPTOMINING != 0)
        assertTrue(tracking and ContentBlocking.AntiTracking.FINGERPRINTING != 0)
        assertEquals(0, tracking and ContentBlocking.AntiTracking.CONTENT)
    }

    @Test
    fun disablingTrackingProtectionTurnsOffAntiTrackingAndEtp() {
        val privacy = Privacy(trackingProtection = false)
        assertEquals(ContentBlocking.AntiTracking.NONE, antiTracking(privacy))
        assertEquals(ContentBlocking.EtpLevel.NONE, protectionLevel(privacy))
        assertFalse(allowBaselineExceptions(privacy))
    }

    @Test
    fun focusingAnInputDoesNotZoomThePage() {
        assertFalse(runtimeSettings(Settings(MemoryPreferences())).inputAutoZoomEnabled)
    }
}
