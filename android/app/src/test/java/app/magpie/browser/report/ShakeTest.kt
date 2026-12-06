package app.magpie.browser.report

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ShakeTest {
    @Test
    fun triggersOnlyAfterTwoSeparatedPeaksWithinWindowAndRespectsCooldown() {
        val detector = ShakeDetector(thresholdG = 2.5f, requiredPeaks = 2, windowMs = 600L, cooldownMs = 2000L, peakGapMs = 150L)

        assertFalse(detector.record(0f, 9.81f, 0f, 0L))
        assertFalse(detector.record(30f, 0f, 0f, 100L))
        assertFalse(detector.record(30f, 0f, 0f, 180L))
        assertTrue(detector.record(30f, 0f, 0f, 300L))

        assertFalse(detector.record(30f, 0f, 0f, 1000L))
        assertFalse(detector.record(30f, 0f, 0f, 1200L))

        assertFalse(detector.record(30f, 0f, 0f, 2400L))
        assertTrue(detector.record(30f, 0f, 0f, 2600L))
    }

    @Test
    fun peaksOutsideWindowDoNotCombineIntoAShake() {
        val detector = ShakeDetector(thresholdG = 2.5f, requiredPeaks = 2, windowMs = 500L, cooldownMs = 2000L, peakGapMs = 150L)

        assertFalse(detector.record(30f, 0f, 0f, 100L))
        assertFalse(detector.record(30f, 0f, 0f, 700L))
        assertTrue(detector.record(30f, 0f, 0f, 950L))
    }
}
