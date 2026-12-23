package app.magpie.browser.report

import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

private const val G = 9.80665f

class ShakeTest {
    @Test
    fun gentleSetDownDoubleTapAlongGravityDoesNotTrigger() {
        val filter = GravityFilter()
        val detector = ShakeDetector()
        val samples = listOf(
            0L to G,
            20L to G,
            40L to G,
            60L to G,
            80L to G,
            100L to 0.7f * G,
            120L to 2.5f * G,
            140L to G,
            160L to G,
            180L to G,
            200L to G,
            220L to G,
            240L to G,
            260L to 2.3f * G,
            280L to G,
            300L to G,
        )

        for ((nowMs, rawZ) in samples) {
            filter.update(0f, 0f, rawZ, nowMs)
            assertFalse(detector.record(filter.linearX, filter.linearY, filter.linearZ, nowMs))
        }
    }

    @Test
    fun impactAndBriefReboundThroughRawSensorPathDoesNotTrigger() {
        val filter = GravityFilter()
        val detector = ShakeDetector()
        val samples = listOf(
            0L to G,
            20L to G,
            40L to G,
            60L to G,
            80L to G,
            100L to 0.3f * G,
            120L to 6.5f * G,
            140L to -1.8f * G,
            160L to 2.6f * G,
            180L to 0.2f * G,
            200L to G,
            220L to G,
            240L to G,
            260L to G,
            280L to G,
            300L to 2.4f * G,
            320L to G,
            340L to G,
        )

        for ((nowMs, rawZ) in samples) {
            filter.update(0f, 0f, rawZ, nowMs)
            assertFalse(detector.record(filter.linearX, filter.linearY, filter.linearZ, nowMs))
        }
    }

    @Test
    fun repeatedStrongSpikesWithoutOpposingReversalsDoNotTrigger() {
        val sameDirectionDetector = ShakeDetector()
        assertFalse(sameDirectionDetector.record(0f, 0f, 3.2f * G, 0L))
        assertFalse(sameDirectionDetector.record(0f, 0f, 3.2f * G, 140L))
        assertFalse(sameDirectionDetector.record(0f, 0f, 3.2f * G, 280L))
        assertFalse(sameDirectionDetector.record(0f, 0f, 3.2f * G, 420L))

        val orthogonalAxesDetector = ShakeDetector()
        assertFalse(orthogonalAxesDetector.record(3.2f * G, 0f, 0f, 0L))
        assertFalse(orthogonalAxesDetector.record(0f, 3.2f * G, 0f, 140L))
        assertFalse(orthogonalAxesDetector.record(0f, 0f, 3.2f * G, 280L))
        assertFalse(orthogonalAxesDetector.record(0f, 3.2f * G, 0f, 420L))
    }

    @Test
    fun hardSingleImpactWithRingingAndBouncesDoesNotTrigger() {
        val detector = ShakeDetector()
        val impactSequence = listOf(
            0L to 8.0f * G,
            20L to -3.5f * G,
            40L to 2.8f * G,
            60L to -2.2f * G,
            100L to -1.0f * G,
            160L to -1.0f * G,
            200L to 4.0f * G,
            260L to -1.0f * G,
            360L to 2.5f * G,
        )

        for ((nowMs, linearZ) in impactSequence) {
            assertFalse(detector.record(0f, 0f, linearZ, nowMs))
        }
    }

    @Test
    fun ordinaryHandlingWalkingRotationAndSingleFlickDoNotTrigger() {
        val filter = GravityFilter()
        val rotationDetector = ShakeDetector()
        for (step in 0..25) {
            val nowMs = step * 20L
            val angle = (step / 25.0) * (PI / 2.0)
            filter.update((sin(angle) * G).toFloat(), (cos(angle) * G).toFloat(), 0f, nowMs)
            assertFalse(rotationDetector.record(filter.linearX, filter.linearY, filter.linearZ, nowMs))
        }

        val walkingDetector = ShakeDetector()
        for (step in 0 until 8) {
            val sign = if (step % 2 == 0) 1f else -1f
            assertFalse(walkingDetector.record(0f, sign * 1.4f * G, 0f, step * 180L))
        }

        val flickDetector = ShakeDetector()
        assertFalse(flickDetector.record(3.2f * G, 0f, 0f, 0L))
        assertFalse(flickDetector.record(-3.0f * G, 0f, 0f, 130L))
        assertFalse(flickDetector.record(0f, 0f, 0f, 260L))
    }

    @Test
    fun deliberateStrongBackAndForthShakeTriggersAndRespectsCooldown() {
        val detector = ShakeDetector()

        assertFalse(detector.record(2.2f * G, 0f, 0f, 0L))
        assertFalse(detector.record(3.4f * G, 0f, 0f, 20L))
        assertFalse(detector.record(2.1f * G, 0f, 0f, 40L))
        assertFalse(detector.record(0f, 2.2f * G, 0f, 80L))
        assertFalse(detector.record(-2.3f * G, 0f, 0f, 140L))
        assertFalse(detector.record(-3.2f * G, 0f, 0f, 160L))
        assertFalse(detector.record(3.1f * G, 0f, 0f, 280L))
        assertTrue(detector.record(-3.0f * G, 0f, 0f, 420L))

        assertFalse(detector.record(3.5f * G, 0f, 0f, 600L))
        assertFalse(detector.record(-3.5f * G, 0f, 0f, 740L))
        assertFalse(detector.record(3.5f * G, 0f, 0f, 880L))
        assertFalse(detector.record(-3.5f * G, 0f, 0f, 1020L))

        assertFalse(detector.record(3.0f * G, 0f, 0f, 2500L))
        assertFalse(detector.record(-3.0f * G, 0f, 0f, 2640L))
        assertFalse(detector.record(3.0f * G, 0f, 0f, 2780L))
        assertTrue(detector.record(-3.0f * G, 0f, 0f, 2920L))
    }

    @Test
    fun deliberateDiagonalShakeWorksThroughGravityFilter() {
        val filter = GravityFilter()
        val detector = ShakeDetector()
        var triggers = 0

        for (step in 0..4) {
            val nowMs = step * 20L
            filter.update(0f, 0f, G, nowMs)
            if (detector.record(filter.linearX, filter.linearY, filter.linearZ, nowMs)) triggers++
        }

        val axisComponent = 0.70710677f * 3.2f * G
        for (step in 5..40) {
            val nowMs = step * 20L
            val elapsedSec = (nowMs - 100L) / 1000.0
            val wave = sin(2.0 * PI * 3.5 * elapsedSec).toFloat()
            filter.update(wave * axisComponent, wave * axisComponent, G, nowMs)
            if (detector.record(filter.linearX, filter.linearY, filter.linearZ, nowMs)) triggers++
        }

        assertEquals(1, triggers)
    }

    @Test
    fun slowStartStillTriggersOnceFourRecentReversalsFitWindow() {
        val slowThenFast = ShakeDetector()
        assertFalse(slowThenFast.record(3.0f * G, 0f, 0f, 0L))
        assertFalse(slowThenFast.record(-3.0f * G, 0f, 0f, 350L))
        assertFalse(slowThenFast.record(3.0f * G, 0f, 0f, 700L))
        assertFalse(slowThenFast.record(-3.0f * G, 0f, 0f, 1050L))
        assertTrue(slowThenFast.record(3.0f * G, 0f, 0f, 1200L))

        val sustainedTooSlow = ShakeDetector()
        assertFalse(sustainedTooSlow.record(3.0f * G, 0f, 0f, 0L))
        assertFalse(sustainedTooSlow.record(-3.0f * G, 0f, 0f, 350L))
        assertFalse(sustainedTooSlow.record(3.0f * G, 0f, 0f, 700L))
        assertFalse(sustainedTooSlow.record(-3.0f * G, 0f, 0f, 1050L))
        assertFalse(sustainedTooSlow.record(3.0f * G, 0f, 0f, 1400L))
    }

    @Test
    fun earlierStrongerSameDirectionBumpDoesNotMaskFreshShake() {
        val detector = ShakeDetector()

        assertFalse(detector.record(5.0f * G, 0f, 0f, 0L))
        assertFalse(detector.record(2.8f * G, 0f, 0f, 280L))
        assertFalse(detector.record(-2.8f * G, 0f, 0f, 420L))
        assertFalse(detector.record(2.8f * G, 0f, 0f, 560L))
        assertTrue(detector.record(-2.8f * G, 0f, 0f, 700L))
    }

    @Test
    fun slowReversalsOutsideGapDoNotCombineIntoAShake() {
        val detector = ShakeDetector()

        assertFalse(detector.record(3.0f * G, 0f, 0f, 0L))
        assertFalse(detector.record(-3.0f * G, 0f, 0f, 450L))
        assertFalse(detector.record(3.0f * G, 0f, 0f, 900L))
        assertFalse(detector.record(-3.0f * G, 0f, 0f, 1350L))

        assertFalse(detector.record(3.0f * G, 0f, 0f, 2000L))
        assertFalse(detector.record(-3.0f * G, 0f, 0f, 2140L))
        assertFalse(detector.record(3.0f * G, 0f, 0f, 2280L))
        assertTrue(detector.record(-3.0f * G, 0f, 0f, 2420L))
    }

    @Test
    fun resetClearsInProgressPeaksWhilePreservingCooldown() {
        val detector = ShakeDetector()

        assertFalse(detector.record(3.0f * G, 0f, 0f, 0L))
        assertFalse(detector.record(-3.0f * G, 0f, 0f, 140L))
        assertFalse(detector.record(3.0f * G, 0f, 0f, 280L))

        detector.reset()

        assertFalse(detector.record(-3.0f * G, 0f, 0f, 420L))
        assertFalse(detector.record(3.0f * G, 0f, 0f, 560L))
        assertFalse(detector.record(-3.0f * G, 0f, 0f, 700L))
        assertTrue(detector.record(3.0f * G, 0f, 0f, 840L))

        detector.reset()

        assertFalse(detector.record(-3.0f * G, 0f, 0f, 1000L))
        assertFalse(detector.record(3.0f * G, 0f, 0f, 1140L))
        assertFalse(detector.record(-3.0f * G, 0f, 0f, 1280L))
        assertFalse(detector.record(3.0f * G, 0f, 0f, 1420L))
    }
}
