package app.magpie.browser.menu

import app.magpie.browser.menu.Command.*
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.settings.MenuStyle
import kotlin.math.abs

enum class Command(val id: String, val label: String) {
    Address("address", "Address"), Menu("menu", "Menu"), Tabs("tabs", "Tabs"),
    Back("back", "Back"), Forward("forward", "Forward"), Reload("reload", "Reload"),
    Save("save", "Save"), Share("share", "Share"), CopyUrl("copy-url", "Copy URL"), NewTab("new", "New tab"),
    Private("private", "New private tab"), Pin("pin", "Pin tab"), Reader("reader", "Reader Mode"),
    Dark("dark", "Force Dark"), Desktop("desktop", "Desktop Site"), Find("find", "Find in page"),
    Print("print", "Print / Save as PDF"), Passwords("passwords", "Passwords"),
    Settings("settings", "Settings"), Close("close", "Close tab");

    val fixed get() = this == Address || this == Menu
}

enum class Placement(val label: String, val edge: Edge, val separate: Boolean) {
    Bottom("Bottom", Edge.Bottom, false), Top("Top", Edge.Top, false),
    Split("Split", Edge.Top, true), TwoRow("Two-row", Edge.Bottom, true);

    val buttons get() = if (separate) Edge.Bottom else edge

    fun capacity(width: Int): Int {
        val reserve = if (separate) 0 else 152
        return ((width - 16 - reserve) / TARGET).coerceIn(1, 4)
    }
}

const val TARGET = 48

enum class Surface { Toolbar, QuickBar, MenuSheet }
enum class Binding(val label: String) { Tap("Tap"), Hold("Hold"), Inward("Inward swipe") }
enum class Presentation(val label: String) { List("List"), Grid("Compact Grid") }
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

sealed interface Band {
    data class Actions(val items: List<Command>, val tiles: Boolean) : Band
    data object Library : Band
    data object TextSize : Band
    data object Receipt : Band
    data object Quick : Band
    data object Customize : Band
}

data class Layout(
    val bar: List<Button>,
    val quick: List<Command>,
    val body: List<Command>,
    val placement: Placement = Placement.Bottom,
    val fullPath: Boolean = false,
    val presentation: Presentation = Presentation.List,
    val style: MenuStyle = MenuStyle.Sheet,
) {
    val taps get() = bar.map(Button::tap)
    val side get() = if (taps.indexOf(Menu) < taps.indexOf(Address)) MenuSide.Left else MenuSide.Right

    init {
        require(bar.size in 2..5 && quick.size in 3..6)
        require(Menu in taps && Address in taps)
        val all = taps + quick + body
        require(all.size == Command.entries.size && all.containsAll(Command.entries))
    }

    fun items(surface: Surface) = when (surface) {
        Surface.Toolbar -> taps
        Surface.QuickBar -> quick
        Surface.MenuSheet -> body
    }

    fun visible(width: Int): List<Button> {
        val optional = bar.filterNot { it.tap.fixed }.take(placement.capacity(width) - 1)
        return bar.filter { it.tap.fixed || it in optional }
    }

    fun bands(width: Int, columns: Int): List<Band> = buildList {
        add(Band.Library)
        val actions = (bar - visible(width).toSet()).map(Button::tap) + body
        val tiles = presentation == Presentation.Grid
        actions.chunked(if (tiles) columns else 1).forEach { add(Band.Actions(it, tiles)) }
        add(Band.TextSize)
        add(Band.Receipt)
        add(Band.Quick)
        add(Band.Customize)
    }

    fun move(action: Command, target: Surface, index: Int, width: Int): Layout? {
        if (action.fixed && target != Surface.Toolbar) return null
        val buttons = bar.filterNot { it.tap == action }.toMutableList()
        val pins = (quick - action).toMutableList()
        val rows = (body - action).toMutableList()
        if (index !in 0..(items(target) - action).size) return null
        when (target) {
            Surface.Toolbar -> buttons.add(index, bar.find { it.tap == action } ?: Button(action))
            Surface.QuickBar -> pins.add(index, action)
            Surface.MenuSheet -> rows.add(index, action)
        }
        if (pins.size !in 3..6) return null
        if (buttons.size > bar.size && buttons.size > placement.capacity(width) + 1) return null
        return copy(bar = buttons, quick = pins, body = rows)
    }

    fun bind(tap: Command, key: Binding, action: Command?): Layout? {
        val button = bar.find { it.tap == tap } ?: return null
        if (tap == Address || action == Address || button.conflict(key, action) != null) return null
        if (key != Binding.Tap) {
            val changed = if (key == Binding.Hold) button.copy(hold = action) else button.copy(inward = action)
            return copy(bar = bar.map { if (it == button) changed else it })
        }
        if (tap == Menu || action == null || action == Menu) return null
        if (bar.find { it.tap == action }?.conflict(key, tap) != null) return null
        fun swap(value: Command) = when (value) { action -> tap; tap -> action; else -> value }
        return copy(bar = bar.map { it.copy(tap = swap(it.tap)) }, quick = quick.map(::swap), body = body.map(::swap))
    }
}

fun preset(preset: Preset): Layout {
    val bar = when (preset) {
        Preset.Magpie -> listOf(Address, Reload, Tabs, Menu)
        Preset.Minimal -> listOf(Address, Menu)
        Preset.Power -> listOf(Back, Address, NewTab, Tabs, Menu)
    }
    val quick = when (preset) {
        Preset.Magpie -> listOf(Back, Forward, Save, Share)
        Preset.Minimal -> listOf(Back, Reload, Save)
        Preset.Power -> listOf(Forward, Reload, Save, Share, Reader, Find)
    }
    return Layout(
        bar.map { if (it == Tabs) Button(it, NewTab.takeUnless { it in bar }, Private) else Button(it) },
        quick,
        Command.entries - bar.toSet() - quick.toSet(),
        placement = if (preset == Preset.Power) Placement.TwoRow else Placement.Bottom,
        presentation = if (preset == Preset.Power) Presentation.Grid else Presentation.List,
    )
}
