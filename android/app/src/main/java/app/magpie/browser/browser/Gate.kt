package app.magpie.browser.browser

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

class Gate {
    private var waiting: MutableList<() -> Unit>? = mutableListOf()

    fun open() {
        val queued = waiting ?: return
        waiting = null
        queued.forEach { it() }
    }

    fun openWithin(scope: CoroutineScope, timeoutMs: Long) {
        scope.launch {
            delay(timeoutMs)
            open()
        }
    }

    fun then(action: () -> Unit) {
        val queued = waiting ?: return action()
        queued += action
    }
}
