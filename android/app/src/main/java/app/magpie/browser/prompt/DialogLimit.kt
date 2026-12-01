package app.magpie.browser.prompt

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

private const val DIALOGS_BEFORE_ESCAPE = 2

class DialogLimit {
    private var shown = 0
    var blocked by mutableStateOf(false)

    val repeating: Boolean get() = shown > DIALOGS_BEFORE_ESCAPE

    fun admit(): Boolean {
        if (blocked) return false
        shown++
        return true
    }

    fun reset() {
        shown = 0
        blocked = false
    }
}
