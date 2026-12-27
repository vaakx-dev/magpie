package app.magpie.browser.menu

import app.magpie.browser.menu.Command.*
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.settings.MenuStyle
import kotlin.math.abs

enum class Command(val id: String, val label: String) {
    Address("address", "Address"), Menu("menu", "More"), Tabs("tabs", "Tabs"),
    Back("back", "Back"), Forward("forward", "Forward"), Reload("reload", "Reload"),
    Save("save", "Save"), Share("share", "Share"), CopyUrl("copy-url", "Copy URL"), NewTab("new", "New tab"),
    Private("private", "New private tab"), Pin("pin", "Pin"), Reader("reader", "Reader"),
    Dark("dark", "Force Dark"), Desktop("desktop", "Desktop Site"), Find("find", "Find on page…"),
    Print("print", "Save PDF"), Passwords("passwords", "Passwords"),
    Settings("settings", "Settings"), Close("close", "Close tab"),
    Hide("hide", "Hide distractions"), TextSize("text-size", "Text size"), Lock("lock", "Single-Tab Lock"),
    AddPage("add-page", "Add page to…"), Website("website", "Website settings"), OpenApp("open-app", "Open in app"),
    History("history", "History"), Bookmarks("bookmarks", "Bookmarks"), Downloads("downloads", "Downloads"),
    Saved("saved", "Play Later");

    val required get() = fixed || this == Tabs || this == Settings

    val fixed get() = this == Address || this == Menu
}

enum class Placement(val label: String, val edge: Edge, val separate: Boolean) {
    Bottom("Bottom", Edge.Bottom, false), Top("Top", Edge.Top, false),
    Split("Split", Edge.Top, true), TwoRow("Two-row", Edge.Bottom, true);

    val buttons get() = if (separate) Edge.Bottom else edge
}

const val TARGET = 48

enum class Surface { Toolbar, QuickBar, Tools, MenuSheet }
enum class Binding(val label: String) { Tap("Tap"), Hold("Hold"), Inward("Inward swipe") }
enum class Presentation(val label: String) { Sheet("Sheet"), Grid("Compact Grid"), List("Classic List") }
enum class Preset { Magpie, Minimal, Power }

data class Button(val tap: Command, val hold: Command? = null, val inward: Command? = null) {
    init {
        val actions = listOfNotNull(tap, hold, inward)
        require(actions.distinct() == actions)
        require(Address !in actions || (tap == Address && actions.size == 1))
    }

    fun binding(key: Binding) = when (key) {
        Binding.Tap -> tap
        Binding.Hold -> hold
        Binding.Inward -> inward
    }

    fun conflict(key: Binding, action: Command?) = Binding.entries.find {
        it != key && action != null && binding(it) == action
    }
}

fun inward(edge: Edge, x: Float, y: Float, threshold: Float): Boolean =
    abs(y) > abs(x) && (if (edge == Edge.Top) y else -y) >= threshold

data class Layout(
    val bar: List<Button>,
    val quick: List<Command>,
    val body: List<Command>,
    val placement: Placement = Placement.Bottom,
    val fullPath: Boolean = false,
    val presentation: Presentation = Presentation.Sheet,
    val style: MenuStyle = MenuStyle.Sheet,
    val tools: List<Command> = emptyList(),
    val floatingBar: Boolean = false,
) {
    val taps get() = bar.map(Button::tap)
    val side get() = if (taps.indexOf(Menu) < taps.indexOf(Address)) MenuSide.Left else MenuSide.Right

    init {
        require(bar.size in 2..5)
        require(Menu in taps && Address in taps)
        val all = taps + quick + tools + body
        require(all.distinct() == all && Settings in all && Tabs in all)
    }

    fun items(surface: Surface) = when (surface) {
        Surface.Toolbar -> taps
        Surface.QuickBar -> quick
        Surface.Tools -> tools
        Surface.MenuSheet -> body
    }

    val available get() = Command.entries.filterNot { it in taps }.sortedBy {
        when (it) {
            NewTab -> 0
            Private -> 1
            Tabs -> 2
            else -> 3
        }
    }
    val insertion get() = if (taps.last() == Menu) bar.lastIndex else bar.size

    fun capacity(width: Int, privateMode: Boolean = false): Int {
        val inner = if (floatingBar) minOf(width - 24, 720) - 12 else width - 16
        val reserve = when {
            placement.separate -> 0
            privateMode -> 184
            else -> 152
        }
        return ((inner - reserve) / TARGET).coerceIn(1, 4)
    }

    fun visible(width: Int, privateMode: Boolean = false): List<Button> {
        val optional = bar.filterNot { it.tap.fixed }
            .sortedWith(compareBy({ it.tap != Tabs }, { abs(taps.indexOf(it.tap) - taps.indexOf(Address)) }))
            .take(capacity(width, privateMode) - 1)
        return bar.filter { it.tap.fixed || it in optional }
    }

    val palette get() = Command.entries.filterNot { it.fixed || it in quick || it in tools || it in body }
    val unplaced get() = palette - taps.toSet()

    fun overflow(width: Int, privateMode: Boolean = false) = (bar - visible(width, privateMode).toSet()).map(Button::tap)

    fun remove(action: Command): Layout? {
        if (action.required) return null
        return copy(bar = bar.filterNot { it.tap == action }, quick = quick - action, tools = tools - action, body = body - action)
    }

    fun move(action: Command, target: Surface, index: Int, width: Int, privateMode: Boolean = false): Layout? {
        if (action.fixed && target != Surface.Toolbar) return null
        val utilities = (tools - action).toMutableList()
        val buttons = bar.filterNot { it.tap == action }.toMutableList()
        val pins = (quick - action).toMutableList()
        val rows = (body - action).toMutableList()
        if (index !in 0..(items(target) - action).size) return null
        when (target) {
            Surface.Toolbar -> buttons.add(index, bar.find { it.tap == action } ?: Button(action))
            Surface.Tools -> utilities.add(index, action)
            Surface.QuickBar -> pins.add(index, action)
            Surface.MenuSheet -> rows.add(index, action)
        }
        if (buttons.size > bar.size && buttons.size > capacity(width, privateMode) + 1) return null
        return copy(bar = buttons, quick = pins, tools = utilities, body = rows)
    }

    fun destination(action: Command, anchor: Command?, after: Boolean): Int? {
        if (anchor == null) return insertion
        val index = (taps - action).indexOf(anchor)
        if (index < 0) return null
        return if (after) index + 1 else index
    }

    fun resetToolbar(): Layout {
        val defaults = preset(Preset.Magpie).bar
        val buttons = if (side == MenuSide.Left) defaults.reversed() else defaults
        val actions = buttons.map(Button::tap).toSet()
        val displaced = taps.filterNot { it in actions || it.fixed }
        return copy(
            bar = buttons,
            quick = quick - actions,
            tools = tools - actions,
            body = (body - actions) + displaced.filterNot { it in quick || it in tools || it in body },
        )
    }

    fun matchingPreset(): Preset? = Preset.entries.find { candidate ->
        preset(candidate).copy(floatingBar = floatingBar) == this
    }

    fun bind(tap: Command, key: Binding, action: Command?): Layout? {
        val button = bar.find { it.tap == tap } ?: return null
        if (tap == Address || action == Address || button.conflict(key, action) != null) return null
        if (key != Binding.Tap) {
            val changed = if (key == Binding.Hold) button.copy(hold = action) else button.copy(inward = action)
            return copy(bar = bar.map { if (it == button) changed else it })
        }
        if (tap.required && action in unplaced) return null
        if (tap == Menu || action == null || action == Menu) return null
        if (bar.find { it.tap == action }?.conflict(key, tap) != null) return null
        fun swap(value: Command) = when (value) { action -> tap; tap -> action; else -> value }
        return copy(bar = bar.map { it.copy(tap = swap(it.tap)) }, quick = quick.map(::swap), tools = tools.map(::swap), body = body.map(::swap))
    }
}

fun preset(preset: Preset): Layout {
    val bar = when (preset) {
        Preset.Magpie -> listOf(Address, NewTab, Tabs, Menu)
        Preset.Minimal -> listOf(Address, Menu)
        Preset.Power -> listOf(Back, Address, NewTab, Tabs, Menu)
    }
    val quick = listOf(Pin, Hide, Dark, Desktop, Save, Back, Forward, Reload, CopyUrl, Private) - bar.toSet()
    return Layout(
        bar.map { if (it == Tabs) Button(it, inward = Private) else Button(it) },
        quick,
        listOf(AddPage, Find, Share, Website, Settings, OpenApp, History, Bookmarks, Downloads, Saved, Passwords, Close, Tabs, NewTab) - bar.toSet(),
        placement = if (preset == Preset.Power) Placement.TwoRow else Placement.Bottom,
        presentation = if (preset == Preset.Power) Presentation.Grid else Presentation.Sheet,
        tools = listOf(TextSize, Reader, Lock, Print),
    )
}

internal fun Layout.migrateLegacy(): Layout {
    val legacy = Command.entries.takeWhile { it != Hide }
    require(quick.size in 3..6 && (taps + quick + body).toSet() == legacy.toSet())
    require(bar.all { listOfNotNull(it.hold, it.inward).all(legacy::contains) })
    return copy(tools = listOf(TextSize, Lock), body = body + listOf(AddPage, Website, Hide, OpenApp, Bookmarks, History, Downloads, Saved))
}

internal val Command.units get() = if (this == TextSize) 3 else 1

internal fun List<Command>.visible(app: String?, editing: Boolean) = if (editing || app != null) this else this - OpenApp

internal fun isVerticalSection(presentation: Presentation, section: Surface) =
    presentation == Presentation.List || (presentation == Presentation.Sheet && section == Surface.MenuSheet)

internal fun List<Command>.pack(columns: Int, grid: Boolean = false): List<List<Command>> {
    val rows = mutableListOf<MutableList<Command>>()
    var remaining = 0
    for (command in this) {
        val span = if (grid && command == TextSize) columns else command.units
        if (span > remaining) {
            rows.add(mutableListOf())
            remaining = columns
        }
        rows.last().add(command)
        remaining -= span
    }
    return rows
}
