package app.magpie.browser.menu

import android.content.Context
import android.content.Intent
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager
import androidx.core.net.toUri
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.AddToHomeScreen
import androidx.compose.material.icons.automirrored.outlined.OpenInNew
import androidx.compose.material.icons.outlined.*
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.magpie.browser.MainActivity
import app.magpie.browser.browser.LockItem
import app.magpie.browser.browser.Panel
import app.magpie.browser.browser.Step
import app.magpie.browser.browser.Tab
import app.magpie.browser.browser.Zoom
import app.magpie.browser.favorite.Destination
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.MenuPanel
import app.magpie.browser.theme.Toggle
import java.util.UUID

private val library = listOf(
    Panel.Bookmarks to Icons.Outlined.Bookmarks, Panel.History to Icons.Outlined.History,
    Panel.Downloads to Icons.Outlined.Download, Panel.Saved to Icons.Outlined.Schedule,
)

private fun shortcut(context: Context, page: Tab): Boolean {
    val manager = context.getSystemService(ShortcutManager::class.java) ?: return false
    if (!manager.isRequestPinShortcutSupported) return false
    val intent = Intent(Intent.ACTION_VIEW, page.url.toUri(), context, MainActivity::class.java)
    val shortcut = ShortcutInfo.Builder(context, UUID.randomUUID().toString())
        .setShortLabel(page.label).setIntent(intent).build()
    return manager.requestPinShortcut(shortcut, null)
}

@Composable
private fun Receipt(controller: Controller) {
    val context = LocalContext.current
    val page = controller.page
    val browser = controller.browser
    var expanded by remember(page?.url) { mutableStateOf(false) }
    val saved = browser.favorites.list.find { it.url == page?.url }
    var lastAdded by remember(page?.url, saved == null) { mutableStateOf<Destination?>(null) }
    val receipt = when {
        saved == null -> ""
        lastAdded != null -> lastAdded?.label.orEmpty()
        saved.later -> "Play Later"
        saved.home -> "Favorites"
        else -> "Bookmarks"
    }
    val toggle: (() -> Unit)? = if (page == null) null else ({ expanded = !expanded })
    Item(controller.icon(Command.Save), "Add page to…", toggle) {
        if (receipt.isNotEmpty()) Text(receipt, style = MaterialTheme.typography.labelMedium)
    }
    if (!expanded || page == null) return
    Column(Modifier.padding(start = 18.dp)) {
        Destination.entries.forEach { destination ->
            val icon = when (destination) {
                Destination.Home -> Icons.Outlined.Star
                Destination.Bookmark -> Icons.Outlined.Bookmarks
                Destination.Later -> Icons.Outlined.Schedule
            }
            Item(icon, destination.label, onClick = {
                browser.favorites.add(page.url, page.title, destination)
                lastAdded = destination
                expanded = false
            })
        }
        Item(Icons.AutoMirrored.Outlined.AddToHomeScreen, "Home screen", onClick = {
            if (!shortcut(context, page)) browser.toast.show("Home screen shortcuts unavailable")
            expanded = false
        })
    }
}

@Composable
private fun TextSize(page: Tab?) {
    Row(Modifier.fillMaxWidth().padding(start = 10.dp), verticalAlignment = Alignment.CenterVertically) {
        Text("Text size", Modifier.weight(1f))
        IconButton(onClick = { page?.zoom(Step.Out) }, enabled = page != null) { Icon(Icons.Outlined.Remove, "Decrease text size") }
        Box(
            Modifier.size(TARGET.dp).clickable(enabled = page != null, onClickLabel = "Reset text size") { page?.zoom(Step.Reset) },
            contentAlignment = Alignment.Center,
        ) { Text((page?.zoom ?: Zoom.DEFAULT).toString(), style = MaterialTheme.typography.labelLarge) }
        IconButton(onClick = { page?.zoom(Step.In) }, enabled = page != null) { Icon(Icons.Outlined.Add, "Increase text size") }
    }
}

@Composable
private fun Tile(
    icon: ImageVector,
    label: String,
    modifier: Modifier,
    compact: Boolean = false,
    enabled: Boolean = true,
    checked: Boolean? = null,
    run: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val tint = if (!enabled) colors.outline else if (checked == true) colors.onPrimaryContainer else colors.onSurface
    Column(
        modifier.clip(CONTROL_SHAPE).background(if (checked == true) colors.primaryContainer else Color.Transparent)
            .semantics { if (checked != null) toggleableState = ToggleableState(checked) }
            .clickable(enabled = enabled, onClick = run).heightIn(min = TARGET.dp).padding(vertical = 6.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Icon(icon, if (compact) label else null, Modifier.size(20.dp), tint)
        if (!compact) Text(label, color = tint, style = MaterialTheme.typography.labelSmall, textAlign = TextAlign.Center)
    }
}

@Composable
private fun ActionRow(controller: Controller, actions: List<Command>, columns: Int, compact: Boolean) {
    Row(Modifier.fillMaxWidth()) {
        actions.forEach { action ->
            Tile(controller.icon(action), controller.label(action), Modifier.weight(1f), compact,
                controller.enabled(action), controller.checked(action)) { controller.run(action) }
        }
        if (actions.size < columns) Spacer(Modifier.weight((columns - actions.size).toFloat()))
    }
}

@Composable
private fun ListAction(controller: Controller, action: Command) {
    val run: (() -> Unit)? = if (controller.enabled(action)) ({ controller.run(action) }) else null
    Item(controller.icon(action), controller.label(action), run) {
        controller.checked(action)?.let { Toggle(it, onChange = { run?.invoke() }) }
    }
}

@Composable
private fun MenuBand(controller: Controller, band: Band, columns: Int, capacity: Int) {
    when (band) {
        Band.Library -> {
            library.chunked(capacity).forEach { group ->
                Row(Modifier.fillMaxWidth()) {
                    group.forEach { (panel, icon) -> Tile(icon, panel.name, Modifier.weight(1f)) { controller.open(panel) } }
                }
            }
            val page = controller.page
            if (page != null) LockItem(controller, page)
            val apps = controller.browser.apps
            val app = remember(page?.url) { page?.url?.let(apps::resolveWebApp) }
            if (page != null && app != null) {
                Item(Icons.AutoMirrored.Outlined.OpenInNew, "Open in ${app.label}", onClick = {
                    controller.leave { if (!apps.open(page.url, app.packageName)) apps.unavailable() }
                })
            }
            Divider()
        }
        is Band.Actions -> if (band.tiles) ActionRow(controller, band.items, columns, false) else ListAction(controller, band.items.single())
        Band.TextSize -> TextSize(controller.page)
        Band.Receipt -> Receipt(controller)
        Band.Quick -> {
            Divider()
            val items = controller.browser.settings.layout.quick
            val rowSize = if (items.size <= capacity) items.size else minOf(capacity, (items.size + 1) / 2)
            items.chunked(rowSize).forEach { ActionRow(controller, it, it.size, true) }
        }
        Band.Customize -> Item(Icons.Outlined.Tune, "Customize", onClick = { controller.open(Panel.Customize) })
    }
}

@Composable
fun MenuSheet(controller: Controller, width: Int, onDismiss: () -> Unit) {
    val settings = controller.browser.settings
    MenuPanel(settings.menuStyle, settings.menuSide, settings.menuEdge, onDismiss) {
        BoxWithConstraints(Modifier.fillMaxWidth().padding(horizontal = 8.dp)) {
            val columns = (maxWidth.value / 92).toInt().coerceIn(1, 4)
            val capacity = (maxWidth.value / TARGET).toInt().coerceAtLeast(1)
            val bands = settings.layout.bands(width, columns)
            val fixed = if (maxHeight >= 280.dp) 2 else 0
            Column {
                Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState())) {
                    bands.dropLast(fixed).forEach { MenuBand(controller, it, columns, capacity) }
                }
                bands.takeLast(fixed).forEach { MenuBand(controller, it, columns, capacity) }
            }
        }
    }
}
