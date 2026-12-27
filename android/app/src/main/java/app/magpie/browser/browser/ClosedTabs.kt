package app.magpie.browser.browser

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue

data class ClosedTab(val space: String, val tab: SavedTab, val index: Int)

data class ClosedBatch(val tabs: List<ClosedTab>, val selectedKey: String? = null, val activeSpace: String? = null)

const val MAX_CLOSED_BATCHES = 20

class ClosedTabs {
    private val stack = ArrayDeque<ClosedBatch>()
    var count by mutableIntStateOf(0)
        private set
    var lastBatchSize by mutableIntStateOf(0)
        private set

    val hasClosed: Boolean get() = count > 0

    fun push(batch: ClosedBatch): List<ClosedTab> {
        if (batch.tabs.isEmpty()) return emptyList()
        stack.addLast(batch)
        val evicted = if (stack.size > MAX_CLOSED_BATCHES) stack.removeFirst().tabs else emptyList()
        sync()
        return evicted
    }

    fun pop(): ClosedBatch? {
        val removed = stack.removeLastOrNull()
        sync()
        return removed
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
                val keptSelected = batch.selectedKey?.takeIf { key -> kept.any { it.tab.key == key } }
                val keptSpace = batch.activeSpace?.takeIf { it != space } ?: kept.last().space
                remaining.addLast(ClosedBatch(kept, keptSelected, keptSpace))
            }
        }
        stack.clear()
        stack.addAll(remaining)
        sync()
        return removed
    }

    fun clear() {
        stack.clear()
        sync()
    }

    private fun sync() {
        count = stack.size
        lastBatchSize = stack.lastOrNull()?.tabs?.size ?: 0
    }
}
