package app.magpie.browser.browser

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Bookmarks
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.AddToPhotos
import androidx.compose.material.icons.outlined.Archive
import androidx.compose.material.icons.outlined.Bookmarks
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.CheckCircleOutline
import androidx.compose.material.icons.outlined.CleaningServices
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.DeleteSweep
import androidx.compose.material.icons.outlined.FilterList
import androidx.compose.material.icons.outlined.GridView
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.outlined.KeyboardArrowDown
import androidx.compose.material.icons.outlined.Language
import androidx.compose.material.icons.outlined.Layers
import androidx.compose.material.icons.outlined.MoreHoriz
import androidx.compose.material.icons.outlined.Restore
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.outlined.Tab
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.magpie.browser.menu.Divider
import app.magpie.browser.menu.Floating
import app.magpie.browser.menu.Item
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Count
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.TextAction

@Composable
internal fun More(switcher: Switcher, hero: Hero, onSettings: () -> Unit, modifier: Modifier = Modifier) {
    Box(modifier, contentAlignment = Alignment.Center) {
        IconButton(onClick = { switcher.menu = true }) { Icon(Icons.Outlined.MoreHoriz, "More") }
        if (switcher.menu) SwitcherMenu(switcher, hero, onSettings)
    }
}

@Composable
private fun SwitcherMenu(switcher: Switcher, hero: Hero, onSettings: () -> Unit) {
    val browser = switcher.browser
    val state = switcher.state
    val sidebar = switcher.view == SwitcherView.Sidebar
    val private = state.mode == Mode.Private
    fun choose(action: () -> Unit): () -> Unit = {
        switcher.menu = false
        action()
    }
    Floating(browser.settings.menuSide, if (sidebar) Edge.Top else Edge.Bottom, onDismiss = { switcher.menu = false }) {
        if (state.mode.showsTabs) {
            if (!private) Item(Icons.Outlined.Language, "Group by site", choose { state.grouped = !state.grouped }) {
                if (state.grouped) Icon(Icons.Outlined.Check, "Selected")
            }
            Item(Icons.Outlined.CheckCircleOutline, "Select", choose { state.selection = emptySet() })
            val targets = switcher.closable
            Item(Icons.Outlined.Close, "Close ${targets.size} unpinned", choose { switcher.close(targets) }.takeIf { targets.isNotEmpty() })
        }
        if (!sidebar) Item(Icons.Outlined.Layers, "Switch to Sidebar view", choose { browser.settings.switcherView = SwitcherView.Sidebar })
        if (switcher.view != SwitcherView.Grid) Item(Icons.Outlined.GridView, "Switch to Grid view", choose { browser.settings.switcherView = SwitcherView.Grid })
        if (switcher.view != SwitcherView.Compact) Item(Icons.Outlined.FilterList, "Compact list", choose { browser.settings.switcherView = SwitcherView.Compact })
        Divider()
        if (state.mode != Mode.Tabs) Item(Icons.Outlined.Tab, "Tabs", choose { switcher.pick(Mode.Tabs) })
        if (!private) {
            if (sidebar) {
                Item(Icons.Outlined.History, "Recently closed", choose { switcher.pick(Mode.RecentlyClosed) })
                Item(Icons.Outlined.Bookmarks, "Saved", choose { switcher.pick(Mode.Saved) })
            }
            Item(Icons.Outlined.Layers, "Spaces", choose { switcher.pick(Mode.Spaces) })
            Item(Icons.Outlined.AddToPhotos, "New space", choose { switcher.creating = true })
            Item(Icons.Outlined.Archive, "Archive", choose { switcher.pick(Mode.Archive) })
            if (browser.closed.hasClosed) {
                val label = if (browser.closed.lastBatchSize > 1) "Reopen closed tabs" else "Reopen closed tab"
                Item(Icons.Outlined.Restore, label, choose { browser.closed.recent.firstOrNull()?.let(browser::reopen); hero.hide() })
            }
            Item(Icons.Outlined.VisibilityOff, "New private tab", choose { browser.openPrivate(); hero.hide() })
        }
        if (state.mode.showsTabs && switcher.tabs.isNotEmpty()) {
            Item(Icons.Outlined.DeleteSweep, "Close all tabs", choose { switcher.pendingClose = switcher.tabs })
        }
        if (!private) {
            Item(Icons.Outlined.CleaningServices, "Delete browsing data", choose { switcher.clearing = true })
            Item(Icons.Outlined.Settings, "Settings", choose(onSettings))
        }
    }
}

@Composable
private fun Modifier.dockSurface(): Modifier = height(56.dp).clip(SWITCHER_SHAPE)
    .background(MaterialTheme.colorScheme.surface).border(HAIRLINE, MaterialTheme.colorScheme.outlineVariant, SWITCHER_SHAPE)

@Composable
private fun Add(switcher: Switcher, hero: Hero, modifier: Modifier) {
    var expanded by remember { mutableStateOf(false) }
    val open = { switcher.open(); hero.hide() }
    Box(modifier.combinedClickable(onClick = open, onLongClick = { expanded = true }), contentAlignment = Alignment.Center) {
        Icon(Icons.Outlined.Add, "New tab")
        DropdownMenu(expanded, onDismissRequest = { expanded = false }) {
            if (switcher.mode != Mode.Private) DropdownMenuItem(text = { Text("New tab") }, onClick = open)
            DropdownMenuItem(text = { Text("New private tab") }, onClick = { switcher.browser.openPrivate(); hero.hide() })
        }
    }
}

@Composable
private fun Destination(switcher: Switcher, mode: Mode, modifier: Modifier) {
    val active = switcher.mode == mode
    val enabled = switcher.state.allows(mode)
    val colors = MaterialTheme.colorScheme
    Box(modifier.height(56.dp).semantics { selected = active; contentDescription = mode.label }
        .clickable(enabled = enabled) { switcher.pick(mode) }.alpha(if (enabled) 1f else 0.38f), contentAlignment = Alignment.Center) {
        Box(Modifier.size(44.dp, 40.dp).clip(CONTROL_SHAPE).background(if (active) colors.surfaceVariant else Color.Transparent),
            contentAlignment = Alignment.Center) {
            when (mode) {
                Mode.RecentlyClosed -> Icon(if (active) Icons.Filled.History else Icons.Outlined.History, null)
                Mode.Saved -> Icon(if (active) Icons.Filled.Bookmarks else Icons.Outlined.Bookmarks, null)
                Mode.Private -> Icon(if (active) Icons.Filled.VisibilityOff else Icons.Outlined.VisibilityOff, null)
                Mode.Tabs -> if (switcher.mode == Mode.Private) Icon(Icons.Outlined.Tab, null) else Count(switcher.tabsIn(switcher.space).size)
                else -> Unit
            }
        }
    }
}

@Composable
internal fun Dock(switcher: Switcher, hero: Hero, onSettings: () -> Unit) {
    val left = switcher.browser.settings.menuSide == MenuSide.Left
    BoxWithConstraints(Modifier.fillMaxWidth().padding(bottom = 8.dp)) {
        val stacked = maxWidth < 320.dp
        val gutter = if (maxWidth < 328.dp) 8.dp else 12.dp
        val modes = listOf(Mode.RecentlyClosed, Mode.Saved, Mode.Private, Mode.Tabs)
        Column(Modifier.padding(horizontal = gutter), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            if (stacked) Add(switcher, hero, Modifier.align(if (left) Alignment.End else Alignment.Start).size(56.dp).dockSurface())
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (!left && !stacked) Add(switcher, hero, Modifier.size(56.dp).dockSurface())
                Row(Modifier.weight(1f).dockSurface(), verticalAlignment = Alignment.CenterVertically) {
                    if (left) More(switcher, hero, onSettings, Modifier.weight(1f))
                    for (mode in if (left) modes.asReversed() else modes) Destination(switcher, mode, Modifier.weight(1f))
                    if (!left) More(switcher, hero, onSettings, Modifier.weight(1f))
                }
                if (left && !stacked) Add(switcher, hero, Modifier.size(56.dp).dockSurface())
            }
        }
    }
}

@Composable
internal fun SpaceButton(switcher: Switcher, narrow: Boolean, modifier: Modifier = Modifier) {
    Row(modifier.height(48.dp).clickable { switcher.pick(Mode.Spaces) }, verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.Center) {
        if (narrow) Icon(Icons.Outlined.Layers, "Spaces, ${switcher.space.name}") else {
            Text(switcher.space.name, Modifier.weight(1f, fill = false), maxLines = 1, overflow = TextOverflow.Ellipsis)
            Icon(Icons.Outlined.KeyboardArrowDown, "Spaces")
        }
    }
}

@Composable
internal fun SidebarBar(switcher: Switcher, hero: Hero) {
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val narrow = maxWidth < 300.dp
        val private = switcher.mode == Mode.Private
        Row(Modifier.fillMaxWidth().height(64.dp).padding(horizontal = if (narrow) 4.dp else 8.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
            Add(switcher, hero, Modifier.size(48.dp))
            if (!private && this@BoxWithConstraints.maxWidth >= 248.dp) SpaceButton(switcher, narrow, Modifier.weight(1f))
            IconButton(onClick = { switcher.pick(if (private) Mode.Tabs else Mode.Private) }) {
                if (private) Icon(Icons.Outlined.Tab, "Tabs") else Icon(Icons.Outlined.VisibilityOff, "Private")
            }
            IconButton(onClick = { switcher.browser.settings.switcherView = SwitcherView.Grid }) { Icon(Icons.Outlined.GridView, "Grid") }
            val done = { hero.zoomTo(Side.Page) }
            if (narrow) IconButton(onClick = done) { Icon(Icons.Outlined.Check, "Done") } else TextAction("Done", onClick = done)
        }
    }
}
