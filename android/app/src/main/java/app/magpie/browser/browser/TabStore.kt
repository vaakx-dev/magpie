package app.magpie.browser.browser

import app.magpie.browser.storage.JsonFile

class TabStore(private val file: JsonFile) {
    private var restored = false
    private var lastSaved: SavedTabs? = null

    fun restore(): SavedTabs? = file.read(::savedTabs).also {
        restored = true
        lastSaved = it
    }

    fun save(tabs: SavedTabs) {
        if (!restored || tabs == lastSaved) return
        lastSaved = tabs
        file.write(tabs::json)
    }

    fun flush(tabs: SavedTabs): Boolean {
        save(tabs)
        return file.flush()
    }
}
