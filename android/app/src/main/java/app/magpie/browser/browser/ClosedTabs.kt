package app.magpie.browser.browser

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

class ClosedTab(val space: String, val tab: SavedTab, val index: Int)

const val MAX_CLOSED_TABS = 20

class ClosedTabs {
    private val stack = ArrayDeque<ClosedTab>()
    var announced by mutableStateOf<ClosedTab?>(null)
        private set

    fun push(closed: ClosedTab): ClosedTab? {
        stack.addLast(closed)
        val evicted = if (stack.size > MAX_CLOSED_TABS) stack.removeFirst() else null
        announced = closed
        return evicted
    }

    fun pop(): ClosedTab? {
        announced = null
        return stack.removeLastOrNull()
    }

    fun containsKey(key: String): Boolean = key.isNotEmpty() && stack.any { it.tab.key == key }

    fun dismiss() {
        announced = null
    }

    fun forget(space: String): List<ClosedTab> {
        val removed = stack.filter { it.space == space }
        stack.removeAll { it.space == space }
        if (announced?.space == space) announced = null
        return removed
    }

    fun clear() {
        stack.clear()
        announced = null
    }
}
