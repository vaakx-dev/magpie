package app.magpie.browser.browser

import androidx.compose.runtime.mutableStateListOf
import app.magpie.browser.space.Space

data class ClosedTab(val space: String, val tab: SavedTab, val index: Int)

data class ClosedBatch(val tabs: List<ClosedTab>, val selectedKey: String? = null, val activeSpace: String? = null)

internal enum class RestoreFocus { Restored, Previous }

internal fun <T> ClosedBatch.primaryTab(
    restored: List<Pair<ClosedTab, T>>,
    open: List<T>,
    focus: RestoreFocus,
    spaceOf: (T) -> String,
    keyOf: (T) -> String,
): T? {
    if (restored.isEmpty()) return null
    val match = when (focus) {
        RestoreFocus.Previous -> open.find { spaceOf(it) == activeSpace && keyOf(it) == selectedKey }
        RestoreFocus.Restored -> restored.find { (entry, _) -> entry.space == activeSpace && entry.tab.key == selectedKey }?.second
    }
    return match
        ?: restored.lastOrNull { it.first.space == activeSpace }?.second
        ?: restored.last().second
}

const val MAX_CLOSED_BATCHES = 20

class ClosedTabs {
    private val stack = mutableStateListOf<ClosedBatch>()
    val recent: List<ClosedBatch> get() = stack.asReversed()
    val count get() = stack.size
    val lastBatchSize get() = stack.lastOrNull()?.tabs?.size ?: 0
    val hasClosed: Boolean get() = count > 0

    fun push(batch: ClosedBatch): List<ClosedTab> {
        val kept = batch.tabs.filterNot { it.space == Space.PRIVATE.id || isBlankUrl(it.tab.url) }
        if (kept.isEmpty()) return emptyList()
        stack.add(batch.copy(
            tabs = kept,
            selectedKey = batch.selectedKey?.takeUnless { key -> batch.activeSpace == Space.PRIVATE.id ||
                batch.tabs.any { it.tab.key == key && it !in kept } },
            activeSpace = batch.activeSpace?.takeUnless { it == Space.PRIVATE.id },
        ))
        val evicted = if (stack.size > MAX_CLOSED_BATCHES) stack.removeAt(0).tabs else emptyList()
        return evicted
    }

    fun pop(): ClosedBatch? = stack.removeLastOrNull()

    fun take(batch: ClosedBatch): ClosedBatch? {
        val index = stack.indexOfFirst { it === batch }
        return if (index < 0) null else stack.removeAt(index)
    }

    fun containsKey(key: String): Boolean =
        key.isNotEmpty() && stack.any { batch -> batch.tabs.any { it.tab.key == key } }

    fun forget(space: String): List<ClosedTab> {
        val removed = mutableListOf<ClosedTab>()
        val remaining = ArrayDeque<ClosedBatch>()
        stack.forEach { batch ->
            val (dropped, kept) = batch.tabs.partition { it.space == space }
            removed += dropped
            if (kept.isNotEmpty()) {
                val keptSelected = batch.selectedKey?.takeUnless { key -> batch.activeSpace == space || dropped.any { it.tab.key == key } }
                val keptSpace = batch.activeSpace?.takeIf { it != space } ?: kept.last().space
                remaining.addLast(ClosedBatch(kept, keptSelected, keptSpace))
            }
        }
        stack.clear()
        stack.addAll(remaining)
        return removed
    }

    fun clear() {
        stack.clear()
    }
}
