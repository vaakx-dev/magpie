package app.magpie.browser.browser

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import app.magpie.browser.site.Site
import app.magpie.browser.space.Space
import app.magpie.browser.space.ordinary

enum class SwitcherView(val label: String) { Grid("Grid"), Compact("Compact list"), Sidebar("Sidebar") }

internal enum class Mode(val search: String) {
    Tabs("Search your tabs"), Spaces("Search your spaces"), Private("Search private tabs"),
    RecentlyClosed("Search recently closed tabs"), Archive("Search archive"), Saved("Search saved pages");

    val label get() = if (this == RecentlyClosed) "Recently closed" else name
    val showsTabs: Boolean get() = this == Tabs || this == Private
}

internal fun sidebarWidth(width: Int) = minOf(390, width * 82 / 100, width - 56).coerceAtLeast(0)

internal fun switcherColumns(view: SwitcherView, mode: Mode, width: Int) =
    if (width >= 314 && (mode == Mode.Spaces || view == SwitcherView.Grid && mode.showsTabs)) 2 else 1

interface SwitcherTab {
    val space: Space
    val pinned: Boolean
    val title: String
    val url: String
}

internal fun ordinarySpaces(spaces: List<Space>): List<Space> = spaces.filter(Space::ordinary)

internal fun matches(query: String, title: String, url: String) = title.contains(query, true) || url.contains(query, true)

internal data class Band<T : SwitcherTab>(val label: String, val tabs: List<T>, val site: Boolean = false) {
    val closable: List<T> get() = tabs.filterNot { it.pinned }
}

internal class SwitcherState(initial: Space) {
    var mode by mutableStateOf(if (initial.ordinary) Mode.Tabs else Mode.Private)
        private set
    var query by mutableStateOf("")
    var selection by mutableStateOf<Set<Long>?>(null)
    var grouped by mutableStateOf(false)

    var later by mutableStateOf(false)
    var detail by mutableStateOf<ClosedBatch?>(null)

    fun allows(next: Mode) = mode != Mode.Private || next.showsTabs

    fun pick(next: Mode) {
        if (!allows(next)) return
        detail = null
        later = false
        mode = next
        query = ""
        selection = null
    }

    fun mark(id: Long) {
        val chosen = selection ?: return
        selection = if (id in chosen) chosen - id else chosen + id
    }

    fun <T : SwitcherTab> tabsIn(tabs: List<T>, space: Space): List<T> {
        if (!space.ordinary) return emptyList()
        return tabs.filter { it.space == space }
    }

    fun <T : SwitcherTab> visible(tabs: List<T>, space: Space): List<T> = when (mode) {
        Mode.Private -> tabs.filter { it.space == Space.PRIVATE }
        Mode.Tabs -> tabsIn(tabs, space)
        else -> emptyList()
    }

    fun <T : SwitcherTab> bands(tabs: List<T>): List<Band<T>> = buildList {
        val search = query.trim()
        val (pins, today) = tabs.filter { matches(search, it.title, it.url) }.partition { it.pinned }
        if (pins.isNotEmpty()) add(Band("Pinned", pins))
        if (today.isEmpty()) return@buildList
        if (!grouped || mode == Mode.Private) {
            add(Band("Today", today))
            return@buildList
        }
        today.groupBy { Site.of(it.url)?.name ?: "Other" }.entries.sortedBy { it.key == "Other" }.forEach { (site, group) ->
            add(Band("$site (${group.size})", group, site = true))
        }
    }
}

internal class Switcher(val browser: Browser) {
    val state = SwitcherState(browser.space)
    val mode get() = state.mode
    val view get() = browser.settings.switcherView
    var menu by mutableStateOf(false)
    var creating by mutableStateOf(false)
    var clearing by mutableStateOf(false)
    var pendingClose by mutableStateOf<List<Tab>?>(null)
    var moving by mutableStateOf<Tab?>(null)

    val spaces get() = ordinarySpaces(browser.spaces.saved)
    val space: Space get() = browser.ordinarySpace
    val tabs: List<Tab> get() = state.visible(browser.tabs, space)

    val bands get() = state.bands(tabs)
    val closable get() = bands.flatMap { it.closable }

    fun tabsIn(space: Space): List<Tab> = state.tabsIn(browser.tabs, space)

    fun pick(mode: Mode) {
        if (!state.allows(mode)) return
        menu = false
        pendingClose = null
        moving = null
        if ((mode == Mode.Private) != (state.mode == Mode.Private)) browser.toast.message?.let(browser.toast::expire)
        state.pick(mode)
        if (mode == Mode.Tabs && !browser.space.ordinary) browser.switch(space)
    }

    fun close(targets: List<Tab>) {
        if (mode == Mode.Private && targets.size > 1) pendingClose = targets else browser.close(targets)
    }

    fun closeSelected() {
        val chosen = state.selection ?: return
        close(tabs.filter { it.id in chosen })
        state.selection = null
    }

    fun open(): Tab? = if (mode == Mode.Private) browser.openPrivate() else browser.open(space)
}
