package app.magpie.browser.browser

import androidx.compose.runtime.mutableStateListOf
import app.magpie.browser.space.Space
import app.magpie.browser.space.ordinary

private const val HOUR_MS = 3_600_000L

enum class AutoArchive(val label: String, private val hours: Int?) {
    Never("Never", null),
    HalfDay("12h", 12),
    Day("24h", 24),
    Week("7d", 7 * 24),
    Month("30d", 30 * 24);

    fun stale(tab: SavedTab, now: Long): Boolean {
        val interval = hours ?: return false
        return tab.lastActiveAt in 1..(now - interval * HOUR_MS)
    }
}

data class ArchivedTab(val space: String, val tab: SavedTab) {
    val eligible: Boolean get() = space != Space.PRIVATE.id && !tab.pinned && !isBlankUrl(tab.url)
}

class ArchivedTabs {
    private val entries = mutableStateListOf<ArchivedTab>()
    val items: List<ArchivedTab> get() = entries.toList()

    fun load(saved: List<ArchivedTab>, spaces: List<Space>) {
        val allowed = spaces.filter(Space::ordinary).mapTo(mutableSetOf(), Space::id)
        entries.clear()
        entries.addAll(saved.filter { it.eligible && it.space in allowed })
    }

    fun archive(space: Space, tab: SavedTab, interval: AutoArchive, now: Long): Boolean {
        if (!space.ordinary || !interval.stale(tab, now)) return false
        val entry = ArchivedTab(space.id, tab)
        if (!entry.eligible) return false
        entries.add(entry)
        return true
    }

    fun take(entry: ArchivedTab, now: Long): SavedTab? {
        if (!entries.remove(entry)) return null
        return entry.tab.copy(lastActiveAt = now)
    }

    fun forget(space: String) = entries.removeAll { it.space == space }

    fun clear() = entries.clear()
}
