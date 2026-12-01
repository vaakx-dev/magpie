package app.magpie.browser.favicon

const val MISS_COOLDOWN_MS = 5 * 60_000L

class Misses {
    private val missedAtMs = mutableMapOf<Origin, Long>()

    fun miss(origin: Origin, atMs: Long) {
        missedAtMs[origin] = atMs
    }

    fun found(origin: Origin) {
        missedAtMs.remove(origin)
    }

    fun recent(origin: Origin, atMs: Long): Boolean = missedAtMs[origin]?.let { atMs - it < MISS_COOLDOWN_MS } == true

    fun clear() = missedAtMs.clear()
}
