package app.magpie.browser.menu

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.address.PLACEHOLDER
import app.magpie.browser.address.ToolbarFrame
import app.magpie.browser.address.ToolbarIcon
import app.magpie.browser.address.fieldCorner
import app.magpie.browser.address.security
import app.magpie.browser.browser.Browser
import app.magpie.browser.space.ordinary
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.host

private const val FULL = "Toolbar full. Remove a button first."

@Composable
internal fun ToolbarEditor(
    browser: Browser,
    layout: Layout,
    width: Int,
    selected: Command?,
    drag: ToolbarDrag,
    select: (Command?) -> Unit,
    change: (Layout) -> Unit,
    openMenu: () -> Unit,
) {
    val privateMode = !browser.space.ordinary
    val visible = layout.visible(width, privateMode)
    val full = layout.bar.size > layout.capacity(width, privateMode)
    val scroll = rememberScrollState()
    var insert by remember(layout, width) { mutableStateOf(false) }
    var notice by remember(layout, selected, width) { mutableStateOf<String?>(null) }
    fun remove(action: Command) {
        if (action.fixed) {
            notice = "${action.label} is always available"
            return
        }
        layout.move(action, Surface.MenuSheet, 0, width, privateMode)?.let(change)
        select(null)
    }
    fun place(action: Command, target: Command?, after: Boolean) {
        if (action == target) return
        val index = layout.destination(action, target, after) ?: return
        val next = layout.move(action, Surface.Toolbar, index, width, privateMode)
        if (next == null) {
            notice = FULL
            return
        }
        change(next)
        select(null)
    }
    fun tap(action: Command) {
        insert = false
        notice = null
        when {
            action !in layout.taps -> place(action, selected, false)
            selected == null -> select(action)
            action == selected -> select(null)
            else -> place(selected, action, layout.taps.indexOf(selected) < layout.taps.indexOf(action))
        }
    }
    drag.AutoScroll(scroll)
    val release: (Command) -> Unit = { action ->
        insert = false
        notice = null
        when {
            drag.position in drag.palette && action in layout.taps -> remove(action)
            !full && drag.position in drag.gap && action !in layout.taps -> place(action, null, false)
            drag.target in layout.taps -> place(action, drag.target, drag.after)
        }
    }
    SideEffect { drag.release = release }
    Box(Modifier.fillMaxSize().onGloballyPositioned { drag.viewport = it.boundsInRoot() }) {
        Column(Modifier.fillMaxSize().verticalScroll(scroll)) {
            Preview(browser, layout, visible, selected, drag, !full, insert, { select(null); insert = true }, ::tap)
            val button = layout.bar.find { it.tap == selected }
            if (button == null || selected == Command.Address || notice != null) {
                val hint = when {
                    selected == Command.Address -> "Address is always available"
                    insert -> "Choose an available action"
                    full -> FULL
                    else -> "Touch and hold to move buttons"
                }
                Box(Modifier.fillMaxWidth().heightIn(min = 48.dp), contentAlignment = Alignment.Center) {
                    Text(notice ?: hint, fontSize = 14.sp, textAlign = TextAlign.Center)
                }
            }
            if (button != null && selected != Command.Address) Bindings(layout, button, change) { remove(button.tap) }
            ToolbarPalette(browser, layout, drag, ::tap)
            TextButton(onClick = openMenu, modifier = Modifier.align(Alignment.CenterHorizontally)) { Text("Customize menu") }
        }
        drag.source?.let { action ->
            Box(
                Modifier.size(TARGET.dp).graphicsLayer {
                    translationX = drag.position.x - drag.viewport.left - size.width / 2
                    translationY = drag.position.y - drag.viewport.top - size.height / 2
                    shadowElevation = 4.dp.toPx()
                    shape = CONTROL_SHAPE
                    scaleX = 1.04f
                    scaleY = 1.04f
                }.background(MaterialTheme.colorScheme.surface, CONTROL_SHAPE),
                contentAlignment = Alignment.Center,
            ) { ToolbarIcon(browser, action) }
        }
    }
}

private fun Modifier.slot(color: Color, after: Boolean?) = drawWithContent {
    drawContent()
    val stroke = 1.dp.toPx()
    val width = if (after == null) size.width else 12.dp.toPx()
    val left = if (after == true) size.width - width else 0f
    drawRoundRect(
        color, Offset(left + stroke, stroke), Size(width - stroke * 2, size.height - stroke * 2), CornerRadius(8.dp.toPx()),
        style = Stroke(stroke, pathEffect = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 3.dp.toPx()))),
    )
}

@Composable
private fun Preview(
    browser: Browser,
    layout: Layout,
    visible: List<Button>,
    selected: Command?,
    drag: ToolbarDrag,
    room: Boolean,
    insert: Boolean,
    tapGap: () -> Unit,
    tap: (Command) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val moving = drag.source
    val eligible = room || moving in layout.taps
    val gap: (@Composable () -> Unit)? = if (!room) null else {
        {
            DisposableEffect(Unit) { onDispose { drag.gap = Rect.Zero } }
            val active = insert || moving != null && moving !in layout.taps && drag.position in drag.gap
            val color = if (active) colors.primary else colors.outline
            Box(
                Modifier.size(TARGET.dp)
                    .onGloballyPositioned { drag.gap = it.boundsInRoot() }
                    .clickable(onClickLabel = "Insert here") { tapGap() }
                    .padding(3.dp)
                    .slot(color, null),
            )
        }
    }
    val slot = @Composable { button: Button, modifier: Modifier ->
        val action = button.tap
        val decoration = when {
            moving == action -> Modifier.alpha(0.35f)
            moving != null && eligible && drag.target == action -> Modifier.slot(colors.primary, drag.after)
            selected == action -> Modifier.border(2.dp, colors.primary, CONTROL_SHAPE)
            moving != null && eligible -> Modifier.slot(colors.outline, null)
            else -> Modifier
        }
        Box(
            modifier.height(TARGET.dp).dragCell(drag, action).clickable { tap(action) }
                .semantics { contentDescription = action.label }.then(decoration).padding(3.dp),
            contentAlignment = Alignment.Center,
        ) {
            if (action == Command.Address) PreviewAddress(browser, layout) else ToolbarIcon(browser, action)
        }
    }
    Box(Modifier.fillMaxWidth().height(160.dp).background(colors.surfaceVariant.copy(alpha = 0.4f))) {
        val alignment = if (layout.placement == Placement.Top || layout.placement == Placement.Split) Alignment.TopCenter else Alignment.BottomCenter
        val frame = if (layout.floatingBar) Modifier else Modifier.background(colors.surface)
        Box(Modifier.align(alignment).then(frame)) { ToolbarFrame(layout, visible, false, gap, slot) }
        if (layout.placement == Placement.Split) {
            Box(Modifier.align(Alignment.BottomCenter).then(frame)) { ToolbarFrame(layout, visible, true, gap, slot) }
        }
    }
    val hidden = layout.bar - visible.toSet()
    if (hidden.isNotEmpty()) Row(Modifier.padding(horizontal = 12.dp), verticalAlignment = Alignment.CenterVertically) {
        Text("Hidden at this width", Modifier.weight(1f), fontSize = 13.sp)
        hidden.forEach { slot(it, Modifier.size(TARGET.dp)) }
    }
}

@Composable
private fun PreviewAddress(browser: Browser, layout: Layout) {
    val tab = browser.tab?.takeUnless { it.blank }
    val (icon, label) = if (!browser.space.ordinary) Icons.Outlined.VisibilityOff to "Private" else security(tab)
    val shape = RoundedCornerShape(fieldCorner(layout.floatingBar, 9.dp))
    Row(
        Modifier.fillMaxSize().background(MaterialTheme.colorScheme.surfaceVariant, shape).padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Icon(icon, label, Modifier.size(16.dp))
        Text(tab?.let { if (layout.fullPath) it.url else host(it.url) } ?: PLACEHOLDER, fontSize = 14.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun ToolbarPalette(browser: Browser, layout: Layout, drag: ToolbarDrag, tap: (Command) -> Unit) {
    val colors = MaterialTheme.colorScheme
    Column(Modifier.fillMaxWidth().onGloballyPositioned { drag.palette = it.boundsInRoot() }.padding(horizontal = 12.dp)) {
        Text("Available Actions", Modifier.padding(horizontal = 4.dp, vertical = 12.dp), fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
        Column(Modifier.background(colors.surface, CARD_SHAPE).padding(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            layout.available.chunked(4).forEach { row ->
                Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    row.forEach { action ->
                        key(action) {
                            Column(
                                Modifier.weight(1f).fillMaxHeight().heightIn(min = 76.dp).dragCell(drag, action)
                                    .alpha(if (drag.source == action) 0.35f else 1f).clickable { tap(action) }
                                    .padding(horizontal = 4.dp, vertical = 6.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.Center,
                            ) {
                                ToolbarIcon(browser, action)
                                Spacer(Modifier.height(6.dp))
                                Text(
                                    action.label,
                                    fontSize = 11.5.sp,
                                    lineHeight = 14.sp,
                                    letterSpacing = 0.sp,
                                    textAlign = TextAlign.Center,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                val location = when (action) {
                                    in layout.quick -> "Quick"
                                    in layout.tools -> "Tools"
                                    in layout.body -> "Menu"
                                    else -> null
                                }
                                location?.let {
                                    Text(it, Modifier.padding(top = 2.dp), fontSize = 11.sp, lineHeight = 13.sp, color = colors.onSurfaceVariant)
                                }
                            }
                        }
                    }
                    repeat(4 - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
    }
}

@Composable
private fun Bindings(layout: Layout, button: Button, change: (Layout) -> Unit, remove: () -> Unit) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly, verticalAlignment = Alignment.CenterVertically) {
        for (binding in listOf(Binding.Hold, Binding.Inward)) {
            var open by remember(button.tap) { mutableStateOf(false) }
            Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                TextButton(onClick = { open = true }) {
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Text(binding.label, textAlign = TextAlign.Center)
                        Text(button.binding(binding)?.label ?: "None", fontSize = 11.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                }
                DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
                    (listOf(null) + (Command.entries - Command.Address)).forEach { action ->
                        val next = layout.bind(button.tap, binding, action)
                        DropdownMenuItem(
                            text = { Text(action?.label ?: "None") },
                            enabled = next != null,
                            trailingIcon = { if (action == button.binding(binding)) Icon(Icons.Outlined.Check, "Selected") },
                            onClick = { next?.let(change); open = false },
                        )
                    }
                }
            }
        }
        if (!button.tap.fixed) TextButton(onClick = remove) { Text("Remove") }
    }
}
