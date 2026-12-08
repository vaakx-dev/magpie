package app.magpie.browser.browser

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue

class ClosedTab(val space: String, val tab: SavedTab, val index: Int)

const val MAX_CLOSED_TABS = 20

class ClosedTabs {
    private val stack = ArrayDeque<ClosedTab>()
    var count by mutableIntStateOf(0)
        private set

    val hasClosed: Boolean get() = count > 0

    fun push(closed: ClosedTab): ClosedTab? {
        stack.addLast(closed)
        val evicted = if (stack.size > MAX_CLOSED_TABS) stack.removeFirst() else null
        count = stack.size
        return evicted
    }

    fun pop(): ClosedTab? {
        val removed = stack.removeLastOrNull()
        count = stack.size
        return removed
    }

    fun containsKey(key: String): Boolean = key.isNotEmpty() && stack.any { it.tab.key == key }

    fun forget(space: String): List<ClosedTab> {
        val removed = stack.filter { it.space == space }
        stack.removeAll { it.space == space }
        count = stack.size
        return removed
    }

    fun clear() {
        stack.clear()
        count = 0
    }
}
