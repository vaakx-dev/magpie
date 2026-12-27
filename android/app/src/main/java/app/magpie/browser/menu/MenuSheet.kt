package app.magpie.browser.menu

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.*
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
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
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.address.ToolbarIcon
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.LockRequest
import app.magpie.browser.browser.Panel
import app.magpie.browser.browser.Step
import app.magpie.browser.browser.Tab
import app.magpie.browser.browser.Zoom
import app.magpie.browser.favorite.Destination
import app.magpie.browser.menu.Command.*
import app.magpie.browser.settings.MenuStyle
import app.magpie.browser.site.HideBar
import app.magpie.browser.space.ordinary
import app.magpie.browser.site.Site
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.FloatingPanel
import app.magpie.browser.theme.Toggle

@Composable
private fun Destinations(controller: Controller, page: Tab, added: (Destination?) -> Unit) {
    val context = LocalContext.current
    val browser = controller.browser
    val saved = controller.bookmark
    Destination.entries.forEach { destination ->
        val (icon, present) = when (destination) {
            Destination.Home -> Icons.Outlined.Star to (saved?.home == true)
            Destination.Bookmark -> Icons.Outlined.Bookmarks to (saved != null)
            Destination.Later -> Icons.Outlined.PlayArrow to (saved?.later == true)
        }
        Item(icon, destination.label, onClick = {
            browser.favorites.add(page.url, page.title, destination)
            added(destination)
        }) { if (present) Glyph(Icons.Outlined.Check) }
    }
    Item(Icons.Outlined.AddToPhotos, "Home screen", onClick = {
        if (!shortcut(context, page)) browser.toast.show("Home screen shortcuts unavailable")
        added(null)
    })
}

@Composable
private fun Stepper(page: Tab?, editing: Boolean) {
    val zoom = if (editing) Zoom.DEFAULT else page?.zoom ?: Zoom.DEFAULT
    Row(Modifier.fillMaxWidth().height(ROW_HEIGHT).border(1.dp, MaterialTheme.colorScheme.outlineVariant, CONTROL_SHAPE)) {
        Step.entries.forEach { step ->
            val enabled = page != null && (step == Step.Reset || zoom.step(step) != zoom)
            val input = if (editing) Modifier else Modifier.clickable(enabled = enabled, onClickLabel = when (step) {
                Step.Out -> "Decrease text size"
                Step.Reset -> "Reset text size"
                Step.In -> "Increase text size"
            }) { page?.zoom(step) }
            Box(Modifier.weight(1f).fillMaxHeight().then(input), contentAlignment = Alignment.Center) {
                val label = when (step) { Step.Out -> "A−"; Step.Reset -> zoom.toString(); Step.In -> "A+" }
                Text(label, style = MaterialTheme.typography.labelLarge,
                    color = if (enabled || editing) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.outline)
            }
            if (step != Step.In) androidx.compose.material3.VerticalDivider(Modifier.padding(vertical = 10.dp))
        }
    }
}

internal fun menuHeaderHost(pageUrl: String?, ordinary: Boolean): String = when {
    !ordinary -> "Private"
    else -> pageUrl?.let(Site::of)?.name ?: "New tab"
}

@Composable
internal fun Tile(
    browser: Browser,
    action: Command,
    label: String,
    modifier: Modifier,
    compact: Boolean = false,
    controller: Controller? = null,
    subtitle: String? = null,
) {
    val colors = MaterialTheme.colorScheme
    val enabled = controller?.enabled(action) != false
    val checked = controller?.checked(action)
    val tint = when { !enabled -> colors.outline; checked == true -> colors.surface; else -> colors.onSurface }
    val input = if (controller == null) Modifier else Modifier.semantics {
        if (checked != null) toggleableState = ToggleableState(checked)
    }.clickable(enabled = enabled) { controller.run(action) }
    val padding = if (compact) Modifier.padding(vertical = 4.dp) else Modifier.padding(horizontal = 4.dp, vertical = 6.dp)
    val description = if (compact && action == Tabs) Modifier.semantics(mergeDescendants = true) { contentDescription = label } else Modifier
    Column(
        modifier.clip(CONTROL_SHAPE).background(if (checked == true) colors.onSurface else Color.Transparent)
            .then(input).then(description).heightIn(min = if (compact) ROW_HEIGHT else 76.dp).then(padding),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        if (action == Tabs) ToolbarIcon(browser, action, tint = tint)
        else Icon(controller?.icon(action) ?: action.icon, if (compact) label else null, Modifier.size(22.dp), tint)
        if (!compact) {
            Text(
                label,
                Modifier.padding(top = 6.dp),
                color = tint,
                fontSize = 11.5.sp,
                lineHeight = 14.sp,
                letterSpacing = 0.sp,
                textAlign = TextAlign.Center,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            subtitle?.let {
                Text(it, Modifier.padding(top = 2.dp), color = colors.onSurfaceVariant, fontSize = 11.sp, lineHeight = 13.sp)
            }
        }
    }
}

@Composable
private fun Action(controller: Controller, action: Command, label: String, receipt: String, editing: Boolean) {
    val run: (() -> Unit)? = if (editing || !controller.enabled(action)) null else ({ controller.run(action) })
    val input = if (editing) Modifier else Modifier.clickable(enabled = run != null, onClick = run ?: {})
    val colors = MaterialTheme.colorScheme
    val tint = if (editing || run != null) colors.onSurface else colors.outline
    Line({ if (action == Tabs) ToolbarIcon(controller.browser, action, tint = tint) else Glyph(action.icon, tint) }, label, input, tint) {
        if (action == AddPage && receipt.isNotEmpty()) Text(receipt, style = MaterialTheme.typography.labelMedium)
        controller.checked(action)?.let { checked ->
            if (editing) Glyph(if (checked) Icons.Outlined.ToggleOn else Icons.Outlined.ToggleOff)
            else Toggle(checked, onChange = { run?.invoke() })
        }
    }
}

@Composable
private fun Strip(
    actions: List<Command>, units: Int, section: Surface, controller: Controller,
    editor: MenuEditor?, grid: Boolean, app: String?,
) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        actions.forEach { action ->
            val span = if (grid && action == TextSize) units else action.units
            val edit = editor?.run { Modifier.target(action, section) } ?: Modifier
            Box(Modifier.weight(span.toFloat()).then(edit), contentAlignment = Alignment.Center) {
                if (action == TextSize) Stepper(controller.page, editor != null)
                else {
                    val label = if (action == OpenApp && app != null) "Open in $app" else if (editor != null) action.label else controller.label(action)
                    Tile(controller.browser, action, label, if (grid) Modifier.fillMaxWidth() else Modifier.size(ROW_HEIGHT), !grid,
                        controller.takeIf { editor == null })
                }
            }
        }
        val remaining = units - actions.sumOf { it.units }
        if (remaining > 0 && !(grid && TextSize in actions)) Spacer(Modifier.weight(remaining.toFloat()))
    }
}

@Composable
private fun MenuContent(
    controller: Controller, layout: Layout, expanded: Boolean, width: Int, receipt: String, editor: MenuEditor?,
) {
    val app = remember(controller.page?.url, editor) {
        if (editor == null && controller.enabled(OpenApp)) controller.page?.url?.let(controller.browser.apps::resolveWebApp)?.label else null
    }
    val editing = editor != null
    val grid = layout.presentation == Presentation.Grid
    val classic = layout.presentation == Presentation.List
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val capacity = (maxWidth / ROW_HEIGHT).toInt().coerceAtLeast(3)
        val splitTools = !grid && !classic && TextSize in layout.tools && (capacity < 6 || androidx.compose.ui.platform.LocalDensity.current.fontScale > 1.3f)
        val columns = minOf(4, capacity)
        val quick = layout.quick.visible(app, editing).pack(if (grid) columns else minOf(5, capacity), grid)
        val t = when { grid -> columns; splitTools -> 3; else -> minOf(6, capacity) }
        val tools = layout.tools.visible(app, editing).pack(t, grid)
        val actions = layout.body.visible(app, editing)
        val overflow = if (editing) emptyList() else layout.overflow(width, !controller.browser.space.ordinary).visible(app, false)
        val list = if (!expanded) actions.take(5) else actions.take(5) + overflow + actions.drop(5)
        @Composable fun group(section: Surface, rows: List<List<Command>>, units: Int) {
            if (rows.isEmpty()) return
            Column {
                rows.forEach { row ->
                    if (isVerticalSection(layout.presentation, section)) {
                        row.forEach { action ->
                            Box(editor?.run { Modifier.target(action, section) } ?: Modifier) {
                                if (action == TextSize) Stepper(controller.page, editing)
                                else Action(controller, action, if (action == OpenApp && app != null) "Open in $app" else controller.label(action), receipt, editing)
                            }
                        }
                    } else Strip(row, units, section, controller, editor, grid, app)
                }
            }
        }
        val q = if (grid) columns else minOf(5, capacity)
        val toolRows = if (splitTools) 2 else 1
        val pinned = !editing && !classic && !grid && maxHeight >= (if (splitTools) 256.dp else 208.dp)
        val spacing = Arrangement.spacedBy(8.dp)
        @Composable fun controls() {
            if (quick.isEmpty()) editor?.Empty(Surface.QuickBar)
            group(Surface.QuickBar, quick.take(1), q)
            if (tools.isEmpty()) editor?.Empty(Surface.Tools)
            group(Surface.Tools, tools.take(toolRows), t)
        }
        @Composable fun rows() {
            if (expanded) {
                group(Surface.QuickBar, quick.drop(1), q)
                group(Surface.Tools, tools.drop(toolRows), t)
            }
            if (!editing && controller.page == null && controller.browser.space.ordinary) {
                Item(Icons.Outlined.Home, "Edit home", onClick = { controller.open(Panel.EditHome) })
            }
            if (list.isEmpty()) editor?.Empty(Surface.MenuSheet)
            group(Surface.MenuSheet, list.pack(columns, grid), columns)
            if (expanded && !editing) layout.unplaced.visible(app, false).takeIf { it.isNotEmpty() }?.let { missing ->
                Column {
                    Heading("All actions")
                    group(Surface.MenuSheet, missing.pack(columns, grid), columns)
                }
            }
        }
        val scroll = if (editing) Modifier else Modifier.verticalScroll(rememberScrollState())
        Column(Modifier.fillMaxWidth().then(if (pinned) Modifier else scroll), verticalArrangement = spacing) {
            controls()
            if (pinned) Column(scroll, verticalArrangement = spacing) { rows() } else rows()
        }
    }
}

@Composable
internal fun MenuCard(
    controller: Controller, width: Int, layout: Layout, expanded: Boolean, expand: (Boolean) -> Unit,
    editor: MenuEditor? = null, back: () -> Unit = {},
) {
    val page = controller.page
    val utility = controller.utility.value.takeIf { editor == null }
    val picking = page?.selecting == true && editor == null
    var minimized by remember(picking) { mutableStateOf(false) }
    val saved = if (editor == null) controller.bookmark else null
    var added by remember(page?.url) { mutableStateOf<Destination?>(null) }
    LaunchedEffect(saved) { if (saved == null) added = null }
    val receipt = when {
        saved == null -> ""
        added != null -> added?.label.orEmpty()
        saved.later -> "Play Later"
        saved.home -> "Favorites"
        else -> "Bookmarks"
    }
    val subview = utility == AddPage || utility == TextSize
    val drag = Modifier.pointerInput(picking, expanded, subview) {
        var distance = 0f
        detectVerticalDragGestures(onDragStart = { distance = 0f }, onDragEnd = {
            if (kotlin.math.abs(distance) >= ROW_HEIGHT.toPx()) {
                if (picking) minimized = distance > 0 else if (distance > 0) back() else expand(true)
            }
        }) { change, dy -> change.consume(); distance += dy }
    }
    androidx.compose.material3.Surface(shape = RoundedCornerShape(16.dp), shadowElevation = 6.dp) {
        Column(Modifier.fillMaxWidth().padding(horizontal = if (width < 336) 8.dp else 12.dp).padding(bottom = if (minimized) 0.dp else 8.dp)) {
            Box(Modifier.fillMaxWidth().height(ROW_HEIGHT).then(drag), contentAlignment = Alignment.Center) {
                if (picking) HideBar(page, Modifier)
                else if (subview) Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    IconButton(onClick = back) { Icon(Icons.AutoMirrored.Outlined.ArrowBack, "Back") }
                    Text(utility.label)
                } else {
                    val host = menuHeaderHost(page?.url, controller.browser.space.ordinary)
                    Text(host, Modifier.align(Alignment.CenterStart).fillMaxWidth(.42f),
                        style = MaterialTheme.typography.labelLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    IconButton(onClick = { expand(!expanded) }) {
                        Icon(if (expanded) Icons.Outlined.KeyboardArrowDown else Icons.Outlined.KeyboardArrowUp,
                            if (expanded) "Collapse" else "Expand")
                    }
                    Box(Modifier.align(Alignment.CenterEnd)) {
                        if (editor != null) editor.Position()
                        else IconButton(onClick = { controller.open(Panel.Customize) }) { Icon(Icons.Outlined.Edit, "Customize menu", Modifier.size(20.dp)) }
                    }
                }
            }
            if (!minimized) when {
                utility == AddPage && page != null -> Column(Modifier.verticalScroll(rememberScrollState())) {
                    Destinations(controller, page) { added = it; back() }
                }
                utility == TextSize -> Stepper(page, false)
                else -> MenuContent(controller, layout, expanded, width, receipt, editor)
            }
            if (utility == Lock && page != null) LockRequest(controller.browser, page, back)
        }
    }
}

@Composable
fun MenuSheet(controller: Controller, width: Int, onDismiss: () -> Unit) {
    val layout = controller.browser.settings.layout
    val page = controller.page
    val picking = page?.selecting == true
    var expanded by rememberSaveable { mutableStateOf(false) }
    val back: () -> Unit = {
        when {
            picking -> page.selectItems(false)
            controller.utility.value != null -> controller.utility.value = null
            expanded -> expanded = false
            else -> onDismiss()
        }
    }
    val card = @Composable { MenuCard(controller, width, layout, expanded, { expanded = it }, back = back) }
    if (layout.style == MenuStyle.Popup && !picking) {
        FloatingPanel(layout.side, layout.placement.buttons, 388.dp, onDismiss, back, card)
        return
    }
    BackHandler(onBack = back)
    Box(Modifier.fillMaxSize()) {
        if (!picking) Box(Modifier.matchParentSize().background(MaterialTheme.colorScheme.scrim)
            .clickable(interactionSource = null, indication = null, onClick = onDismiss))
        BoxWithConstraints(Modifier.fillMaxSize().safeDrawingPadding(), contentAlignment = Alignment.BottomCenter) {
            val cap = when { expanded -> maxHeight - 24.dp; maxHeight < 480.dp -> maxHeight - 16.dp; else -> maxHeight * .52f }
            Box(Modifier.padding(horizontal = if (width < 336) 8.dp else 12.dp).padding(bottom = 8.dp)
                .widthIn(max = 440.dp).heightIn(max = cap.coerceAtLeast(ROW_HEIGHT))) { card() }
        }
    }
}
