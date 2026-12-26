package app.magpie.browser.menu

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.automirrored.outlined.ArrowForward
import androidx.compose.material.icons.outlined.*
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import app.magpie.browser.address.ToolbarRow
import app.magpie.browser.settings.MenuStyle
import app.magpie.browser.settings.Settings
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Sheet

private fun Modifier.selection(active: Boolean, color: Color) = clip(CONTROL_SHAPE).background(if (active) color else Color.Transparent)

@Composable
private fun <T> Options(items: List<T>, current: T?, label: (T) -> String, select: (T) -> Unit) {
    FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly) {
        items.forEach { value ->
            TextButton(
                onClick = { select(value) },
                modifier = Modifier.selection(value == current, MaterialTheme.colorScheme.surfaceVariant),
            ) { Text(label(value)) }
        }
    }
}

@Composable
private fun Preview(layout: Layout, width: Int, selected: Command, select: (Command) -> Unit) {
    val buttons = layout.visible(width)
    val colors = MaterialTheme.colorScheme
    val address = @Composable { modifier: Modifier ->
        Box(
            modifier.height(TARGET.dp).clip(CONTROL_SHAPE)
                .background(if (selected == Command.Address) colors.primaryContainer else colors.surfaceVariant)
                .clickable { select(Command.Address) }.padding(horizontal = 12.dp),
            contentAlignment = Alignment.CenterStart,
        ) { Text(if (layout.fullPath) "example.org/news" else "example.org", maxLines = 1) }
    }
    val tool = @Composable { button: Button ->
        IconButton(
            onClick = { select(button.tap) },
            modifier = Modifier.size(TARGET.dp).selection(selected == button.tap, colors.primaryContainer),
        ) { Icon(button.tap.icon, button.tap.label) }
    }
    if (layout.placement.separate) {
        ToolbarRow(buttons.filter { it.tap == Command.Address }, address, tool)
        if (layout.placement == Placement.Split) Divider()
        ToolbarRow(buttons.filterNot { it.tap == Command.Address }, address, tool)
    } else ToolbarRow(buttons, address, tool)
}

@Composable
private fun Bindings(layout: Layout, button: Button, change: (Layout, Command) -> Unit) {
    val tap = button.tap
    var key by rememberSaveable(tap) { mutableStateOf(if (tap == Command.Menu) Binding.Hold else Binding.Tap) }
    val options = Binding.entries.filterNot { tap == Command.Menu && it == Binding.Tap }
    Options(options, key, Binding::label) { key = it }
    if (key == Binding.Inward) Heading("Swipe ${layout.placement.buttons.towardPage} toward page")
    if (key != Binding.Tap) {
        Item(Icons.Outlined.Block, "None", onClick = { layout.bind(tap, key, null)?.let { change(it, tap) } }) {
            if (button.binding(key) == null) Glyph(Icons.Outlined.Check)
        }
    }
    Command.entries.filterNot { it == Command.Address || (key == Binding.Tap && it == Command.Menu) }.forEach { action ->
        val next = layout.bind(tap, key, action)
        val assigned = button.binding(key) == action
        val apply = next?.let { { change(it, if (key == Binding.Tap) action else tap) } }
        Item(action.icon, action.label, apply) {
            when {
                assigned -> Glyph(Icons.Outlined.Check)
                next == null -> Text(button.conflict(key, action)?.label ?: "Conflict")
                key == Binding.Tap -> Glyph(Icons.Outlined.SwapHoriz)
            }
        }
    }
}

@Composable
private fun ToolbarEditor(layout: Layout, width: Int, selected: Command, change: (Layout, Command) -> Unit) {
    val index = layout.taps.indexOf(selected)
    val button = layout.bar[index]
    val left = layout.move(selected, Surface.Toolbar, index - 1, width)
    val right = layout.move(selected, Surface.Toolbar, index + 1, width)
    val add = layout.body.firstOrNull()?.let { layout.move(it, Surface.Toolbar, layout.taps.indexOf(Command.Menu), width) }
    val remove = layout.move(selected, Surface.MenuSheet, 0, width)
    Row(verticalAlignment = Alignment.CenterVertically) {
        IconButton(enabled = left != null, onClick = { left?.let { change(it, selected) } }) {
            Icon(Icons.AutoMirrored.Outlined.ArrowBack, "Move left")
        }
        IconButton(enabled = right != null, onClick = { right?.let { change(it, selected) } }) {
            Icon(Icons.AutoMirrored.Outlined.ArrowForward, "Move right")
        }
        if (remove != null) IconButton(onClick = { change(remove, Command.Address) }) { Icon(Icons.Outlined.DeleteOutline, "Remove button") }
        Spacer(Modifier.weight(1f))
        TextButton(enabled = add != null, onClick = { add?.let { change(it, layout.body.first()) } }) {
            Text(if (add == null) "Bar full" else "Add button")
        }
    }
    val overflow = layout.bar - layout.visible(width).toSet()
    overflow.forEach { Item(it.tap.icon, "${it.tap.label} · in menu", onClick = { change(layout, it.tap) }) }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Heading(selected.label)
        Spacer(Modifier.weight(1f))
        val reset = preset(Preset.Magpie).bar.find { it.tap == selected } ?: Button(selected)
        if (reset != button) TextButton(onClick = {
            change(layout.copy(bar = layout.bar.map { if (it == button) reset else it }), selected)
        }) { Text("Reset gestures") }
    }
    if (selected != Command.Address) {
        Bindings(layout, button, change)
        return
    }
    Options(listOf(false, true), layout.fullPath, { if (it) "Full path" else "Domain only" }) {
        change(layout.copy(fullPath = it), selected)
    }
    Heading("Bar position")
    Options(Placement.entries, layout.placement, Placement::label) { change(layout.copy(placement = it), selected) }
    Heading("Presets")
    Options(Preset.entries, null, Preset::name) { change(preset(it), Command.Address) }
}

@Composable
private fun Order(layout: Layout, surface: Surface, width: Int, change: (Layout) -> Unit) {
    val pinned = surface == Surface.QuickBar
    val target = if (pinned) Surface.MenuSheet else Surface.QuickBar
    val items = layout.items(surface)
    Heading(if (pinned) "QuickBar · ${items.size} of 6" else "Menu")
    items.forEachIndexed { index, action ->
        val earlier = layout.move(action, surface, index - 1, width)
        val later = layout.move(action, surface, index + 1, width)
        val move = layout.move(action, target, if (pinned) 0 else layout.quick.size, width)
        Row(verticalAlignment = Alignment.CenterVertically) {
            Glyph(action.icon)
            Text(action.label, Modifier.weight(1f).padding(start = 8.dp))
            IconButton(enabled = earlier != null, onClick = { earlier?.let(change) }) { Icon(Icons.Outlined.ArrowUpward, "Move earlier") }
            IconButton(enabled = later != null, onClick = { later?.let(change) }) { Icon(Icons.Outlined.ArrowDownward, "Move later") }
            IconButton(enabled = move != null, onClick = { move?.let(change) }) {
                if (pinned) Icon(Icons.Outlined.Remove, "Unpin") else Icon(Icons.Outlined.Add, "Pin to QuickBar")
            }
        }
    }
}

@Composable
fun Customize(settings: Settings, width: Int, close: () -> Unit) {
    val layout = settings.layout
    var selected by rememberSaveable { mutableStateOf(Command.Address) }
    var menu by rememberSaveable { mutableStateOf(false) }
    var previous by remember { mutableStateOf<Layout?>(null) }
    val change = { next: Layout ->
        if (next != layout) {
            previous = layout
            settings.layout = next
        }
    }
    Sheet(close) {
        val highlight = MaterialTheme.colorScheme.surfaceVariant
        FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly) {
            TextButton(onClick = { menu = false; selected = Command.Address }, Modifier.selection(!menu, highlight)) { Text("Toolbar") }
            TextButton(onClick = { menu = true }, Modifier.selection(menu, highlight)) { Text("Menu") }
            IconButton(onClick = { previous?.let { settings.layout = it }; previous = null }, enabled = previous != null) {
                Icon(Icons.Outlined.Restore, "Undo")
            }
            TextButton(onClick = { change(preset(Preset.Magpie)); selected = Command.Address }) { Text("Reset") }
            TextButton(onClick = close) { Text("Done") }
        }
        val current = selected.takeIf { it in layout.taps } ?: Command.Address
        if (!menu) Preview(layout, width, current) { selected = it }
        key(menu, current) {
            Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).padding(horizontal = 12.dp)) {
                if (menu) {
                    Options(MenuStyle.entries, layout.style, MenuStyle::label) { change(layout.copy(style = it)) }
                    Options(Presentation.entries, layout.presentation, Presentation::label) { change(layout.copy(presentation = it)) }
                    Order(layout, Surface.QuickBar, width, change)
                    Order(layout, Surface.MenuSheet, width, change)
                } else ToolbarEditor(layout, width, current) { next, action -> change(next); selected = action }
            }
        }
    }
}
