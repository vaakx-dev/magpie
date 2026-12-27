package app.magpie.browser.menu

import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.*
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.Undo
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import app.magpie.browser.address.ToolbarIcon
import app.magpie.browser.browser.Browser
import app.magpie.browser.favorite.EditHome
import app.magpie.browser.settings.MenuStyle
import app.magpie.browser.settings.Settings
import app.magpie.browser.settings.decodeLayout
import app.magpie.browser.settings.encode
import app.magpie.browser.space.ordinary
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.SyncDialogSystemBars
import kotlin.math.roundToInt

private data class Slot(val action: Command, val section: Surface?)

internal class MenuEditor(initial: Layout, previous: Layout? = null) {
    var layout by mutableStateOf(initial)
        private set
    var undo by mutableStateOf(previous)
        private set
    var selected by mutableStateOf<Command?>(null)
    var expanded by mutableStateOf(false)
    var toolbar by mutableStateOf(false)
    var dragging by mutableStateOf<Command?>(null)
        private set
    var pointer by mutableStateOf(Offset.Zero)
        private set
    private val bounds = mutableMapOf<Slot, Rect>()
    private val empty = mutableMapOf<Surface, Rect>()
    var palette = Rect.Zero
    var width = 0
    var privateMode = false
    var message by mutableStateOf<String?>(null)

    fun change(next: Layout?) {
        if (next == null) {
            message = "This action must stay available."
            return
        }
        if (layout != next) {
            undo = layout
            layout = next
        }
        message = null
        selected = null
    }

    fun restore() {
        change(undo)
        undo = null
    }

    fun reset() {
        val default = preset(Preset.Magpie)
        val bar = layout.bar.filter { it.tap in default.taps }
        change(layout.copy(
            bar = bar,
            quick = default.quick,
            tools = default.tools,
            body = default.body + (default.taps - bar.map(Button::tap).toSet()),
            style = default.style,
            presentation = default.presentation,
        ))
        expanded = false
    }

    fun place(action: Command, section: Surface, anchor: Command? = null, after: Boolean = false) {
        val items = layout.items(section) - action
        val index = if (anchor == null) items.size else items.indexOf(anchor)
        if (index < 0) return
        change(layout.move(action, section, index + if (after) 1 else 0, width, privateMode))
        val limit = when (section) { Surface.QuickBar -> 5; Surface.Tools -> 6; else -> 5 }
        val placed = layout.items(section).takeWhile { it != action } + action
        if (section == Surface.MenuSheet && placed.size > limit || section != Surface.MenuSheet && placed.sumOf { it.units } > limit) expanded = true
    }

    private fun tap(slot: Slot) {
        val current = selected
        when {
            slot.section == null -> place(slot.action, Surface.MenuSheet)
            current == slot.action -> selected = null
            current == null -> selected = slot.action
            else -> place(current, slot.section, slot.action, layout.items(slot.section).indexOf(current) in 0 until layout.items(slot.section).indexOf(slot.action))
        }
    }

    fun cancel() {
        dragging = null
        selected = null
    }

    private fun drop() {
        val action = dragging ?: return
        val vacant = empty.entries.firstOrNull { pointer in it.value }?.key
        val target = bounds.entries.firstOrNull { it.key.section != null && pointer in it.value }
        cancel()
        val section = target?.key?.section
        if (vacant != null) place(action, vacant)
        else if (section != null) {
            val center = target.value.center
            val after = if (isVerticalSection(layout.presentation, section)) pointer.y > center.y else pointer.x > center.x
            place(action, section, target.key.action, after)
        } else if (pointer in palette) change(layout.remove(action))
    }

    @Composable
    fun Empty(section: Surface) {
        DisposableEffect(section) { onDispose { empty.remove(section) } }
        val label = when (section) {
            Surface.QuickBar -> "Quick controls"
            Surface.Tools -> "Tools"
            Surface.MenuSheet -> "Actions"
            Surface.Toolbar -> return
        }
        Box(Modifier.fillMaxWidth().height(ROW_HEIGHT).dashed().onGloballyPositioned { empty[section] = it.boundsInRoot() }
            .clickable(enabled = selected != null) { selected?.let { place(it, section) } }, contentAlignment = Alignment.Center) { Text(label) }
    }

    @Composable
    fun Modifier.target(action: Command, section: Surface?): Modifier {
        val slot = Slot(action, section)
        DisposableEffect(slot) { onDispose { bounds.remove(slot) } }
        val outline = if (selected == action) Modifier.border(2.dp, MaterialTheme.colorScheme.onSurface, CONTROL_SHAPE) else Modifier
        val hover = dragging != null && section != null && bounds[slot]?.contains(pointer) == true
        return then(outline).then(if (hover) Modifier.dashed() else Modifier).alpha(if (dragging == action) .35f else 1f)
            .onGloballyPositioned { bounds[slot] = it.boundsInRoot() }
            .pointerInput(slot) {
                detectDragGesturesAfterLongPress(onDragStart = {
                    pointer = (bounds[slot]?.topLeft ?: Offset.Zero) + it
                    dragging = action
                }, onDragCancel = ::cancel, onDragEnd = ::drop) { change, delta ->
                    change.consume()
                    pointer += delta
                }
            }.clickable { tap(slot) }
    }

    @Composable
    fun Position() {
        var open by remember { mutableStateOf(false) }
        TextButton(onClick = { open = true }) { Text("Position") }
        DropdownMenu(open, { open = false }) {
            MenuStyle.entries.forEach { style ->
                DropdownMenuItem(text = { Text(style.label) }, onClick = { change(layout.copy(style = style)); open = false })
            }
            DropdownMenuItem(text = { Text("Customize toolbar") }, onClick = { toolbar = true; open = false })
        }
    }
}

@Composable
private fun Modifier.dashed(): Modifier {
    val color = MaterialTheme.colorScheme.outline
    return drawBehind {
        val stroke = Stroke(1.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 3.dp.toPx())))
        drawRoundRect(color, cornerRadius = CornerRadius(8.dp.toPx()), style = stroke)
    }
}

@Composable
private fun Palette(browser: Browser, editor: MenuEditor) {
    val layout = editor.layout
    Column(Modifier.fillMaxWidth().onGloballyPositioned { editor.palette = it.boundsInRoot() }.padding(top = 12.dp)) {
        Text("Available Actions", Modifier.padding(start = 4.dp, bottom = 12.dp), style = MaterialTheme.typography.titleMedium)
        Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(MaterialTheme.colorScheme.surface).padding(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp)) {
            if (layout.palette.isEmpty()) Text("All actions placed")
            layout.palette.chunked(4).forEach { row ->
                Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    row.forEach { action ->
                        Tile(
                            browser = browser,
                            action = action,
                            label = action.label,
                            modifier = with(editor) { Modifier.weight(1f).fillMaxHeight().target(action, null) },
                            subtitle = if (action in layout.taps) "Toolbar" else null,
                        )
                    }
                    repeat(4 - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
    }
}

@Composable
private fun Selection(editor: MenuEditor, action: Command) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly) {
        listOf(Surface.QuickBar to "Quick", Surface.Tools to "Tools", Surface.MenuSheet to "Actions").forEach { (section, label) ->
            TextButton(onClick = { editor.place(action, section) }) { Text(label) }
        }
        if (!action.required) TextButton(onClick = { editor.change(editor.layout.remove(action)) }) { Text("Remove") }
    }
}

@Composable
private fun <T> Options(items: List<T>, current: T?, label: (T) -> String, select: (T) -> Unit) {
    val active = MaterialTheme.colorScheme.surfaceVariant
    FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly) {
        items.forEach { value ->
            TextButton(
                onClick = { select(value) },
                modifier = Modifier.clip(CONTROL_SHAPE).background(if (value == current) active else androidx.compose.ui.graphics.Color.Transparent),
            ) { Text(label(value)) }
        }
    }
}

@Composable
private fun NewTabOptions(settings: Settings) {
    var editing by remember { mutableStateOf(false) }
    Column(Modifier.fillMaxWidth().padding(top = 12.dp)) {
        Heading(if (settings.homeRecent) "New tab · Custom" else "New tab")
        val favorites = settings.homeFavorites.takeUnless { settings.homeRecent }
        Options(listOf(true, false), favorites, { if (it) "Favorites" else "Blank" }) {
            if (it) {
                settings.homeFavorites = true
                settings.homeRecent = false
            } else settings.useBlankHome()
        }
        TextButton(onClick = { editing = true }) { Text("Edit home") }
    }
    if (editing) EditHome(settings) { editing = false }
}

@Composable
private fun MenuBody(controller: Controller, editor: MenuEditor, width: Int) {
    val layout = editor.layout
    val scroll = rememberScrollState()
    var viewport by remember { mutableStateOf(Rect.Zero) }
    val edge = with(LocalDensity.current) { 32.dp.toPx() }
    LaunchedEffect(editor.dragging) {
        if (editor.dragging == null) return@LaunchedEffect
        var last = withFrameNanos { it }
        while (editor.dragging != null) {
            val now = withFrameNanos { it }
            val y = editor.pointer.y
            val speed = when {
                y < viewport.top + edge -> -1
                y > viewport.bottom - edge -> 1
                else -> 0
            }
            if (speed != 0) scroll.scrollBy(speed * edge * 15 * (now - last) / 1e9f)
            last = now
        }
    }
    Column(
        Modifier.fillMaxWidth().onGloballyPositioned { viewport = it.boundsInRoot() }.verticalScroll(scroll)
            .padding(horizontal = if (width < 336) 8.dp else 12.dp).padding(bottom = 16.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Options(Presentation.entries, layout.presentation, Presentation::label) { editor.change(layout.copy(presentation = it)) }
        Spacer(Modifier.height(8.dp))
        Box(Modifier.widthIn(max = 440.dp)) {
            MenuCard(controller, width, layout, editor.expanded, { editor.expanded = it }, editor, { editor.expanded = false })
        }
        editor.selected?.let { Selection(editor, it) }
        Palette(controller.browser, editor)
        Column(Modifier.fillMaxWidth().padding(top = 12.dp)) {
            Heading("Layout presets")
            Options(Preset.entries, layout.matchingPreset(), Preset::name) { editor.change(preset(it).copy(floatingBar = layout.floatingBar)) }
        }
        if (controller.browser.space.ordinary) NewTabOptions(controller.browser.settings)
    }
}

private val editorSaver = listSaver<MenuEditor, String>(
    save = { listOf(it.layout.encode(), it.undo?.encode().orEmpty(), it.expanded.toString(), it.toolbar.toString()) },
    restore = { MenuEditor(requireNotNull(decodeLayout(it[0])), decodeLayout(it[1])).apply { expanded = it[2].toBoolean(); toolbar = it[3].toBoolean() } },
)

@Composable
private fun CustomizeContent(
    controller: Controller,
    width: Int,
    startOnToolbar: Boolean,
    inDialog: Boolean,
    close: () -> Unit,
) {
    val settings = controller.browser.settings
    val editor = rememberSaveable(startOnToolbar, saver = editorSaver) { MenuEditor(settings.layout).apply { toolbar = startOnToolbar } }
    editor.width = width
    editor.privateMode = !controller.browser.space.ordinary
    var toolbarSelected by rememberSaveable { mutableStateOf<Command?>(null) }
    val drag = remember { ToolbarDrag() }
    var discard by remember { mutableStateOf(false) }
    var reset by remember { mutableStateOf(false) }
    fun clearToolbar() {
        drag.cancel()
        toolbarSelected = null
    }
    val onBack: () -> Unit = {
        when {
            drag.source != null || toolbarSelected != null -> clearToolbar()
            editor.selected != null || editor.dragging != null -> editor.cancel()
            editor.toolbar != startOnToolbar -> editor.toolbar = startOnToolbar
            editor.layout != settings.layout -> discard = true
            else -> close()
        }
    }
    val body = @Composable {
        if (discard || reset) AlertDialog(
            onDismissRequest = { discard = false; reset = false },
            title = { Text(if (discard) "Discard changes?" else "Move toolbar actions back to the menu?") },
            confirmButton = {
                TextButton(onClick = {
                    if (discard) close() else editor.reset()
                    reset = false
                }) { Text(if (discard) "Discard" else "Reset") }
            },
            dismissButton = { TextButton(onClick = { discard = false; reset = false }) { Text("Keep editing") } },
        )
        androidx.compose.material3.Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.surfaceContainerLow) {
            Column(Modifier.safeDrawingPadding()) {
                Row(
                    Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(horizontal = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    TextButton(onClick = {
                        clearToolbar()
                        if (editor.toolbar) editor.change(editor.layout.resetToolbar())
                        else if ((editor.layout.taps - preset(Preset.Magpie).taps.toSet()).isNotEmpty()) reset = true
                        else editor.reset()
                    }) { Text("Reset") }
                    Text(if (editor.toolbar) "Customize toolbar" else "Customize menu", style = MaterialTheme.typography.titleMedium)
                    TextButton(onClick = {
                        clearToolbar()
                        if (editor.layout == settings.layout || settings.saveLayout(editor.layout)) close()
                        else editor.message = "Couldn't save changes. Try again."
                    }) { Text("Done") }
                }
                Box(Modifier.weight(1f)) {
                    if (editor.toolbar) {
                        ToolbarEditor(
                            browser = controller.browser,
                            layout = editor.layout,
                            width = width,
                            selected = toolbarSelected,
                            drag = drag,
                            select = { toolbarSelected = it },
                            change = { editor.change(it) },
                            openMenu = { clearToolbar(); editor.toolbar = false },
                        )
                    } else MenuBody(controller, editor, width)
                }
                if (editor.undo != null || editor.message != null) {
                    Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                        Text(editor.message ?: "", Modifier.weight(1f))
                        if (editor.undo != null) IconButton(onClick = { clearToolbar(); editor.restore() }) {
                            Icon(Icons.AutoMirrored.Outlined.Undo, "Undo")
                        }
                    }
                }
            }
            editor.dragging?.let { action ->
                Box(Modifier.fillMaxSize()) {
                    androidx.compose.material3.Surface(
                        Modifier.offset {
                            IntOffset(editor.pointer.x.roundToInt() - 24.dp.roundToPx(), editor.pointer.y.roundToInt() - 24.dp.roundToPx())
                        }.size(50.dp),
                        shape = CONTROL_SHAPE,
                        shadowElevation = 4.dp,
                    ) { Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { ToolbarIcon(controller.browser, action) } }
                }
            }
        }
    }
    if (inDialog) {
        Dialog(onBack, DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false)) {
            SyncDialogSystemBars()
            body()
        }
    } else {
        BackHandler(onBack = onBack)
        body()
    }
}

@Composable
fun Customize(controller: Controller, width: Int, close: () -> Unit) {
    CustomizeContent(controller, width, startOnToolbar = false, inDialog = false, close = close)
}

@Composable
fun Customize(browser: Browser, close: () -> Unit) {
    val density = LocalDensity.current
    val width = with(density) { LocalWindowInfo.current.containerSize.width.toDp().value.toInt() }
    val utility = remember { mutableStateOf<Command?>(null) }
    val controller = Controller(browser, LocalActivity.current, open = {}, dismiss = {}, tabs = {}, utility = utility)
    CustomizeContent(controller, width, startOnToolbar = true, inDialog = true, close = close)
}
