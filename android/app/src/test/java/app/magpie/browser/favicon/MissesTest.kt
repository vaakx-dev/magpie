package app.magpie.browser.favicon

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class MissesTest {
    private val origin = checkNotNull(Origin.of("https://example.com/page"))

    @Test
    fun aMissedIconIsRetriedOnceTheCooldownPasses() {
        val misses = Misses()
        misses.miss(origin, atMs = 1_000L)
        assertTrue(misses.recent(origin, atMs = 1_000L + MISS_COOLDOWN_MS - 1))
        assertFalse(misses.recent(origin, atMs = 1_000L + MISS_COOLDOWN_MS))
    }

    @Test
    fun aFoundIconIsNoLongerTreatedAsMissing() {
        val misses = Misses()
        misses.miss(origin, atMs = 1_000L)
        misses.found(origin)
        assertFalse(misses.recent(origin, atMs = 1_000L))
    }
}
