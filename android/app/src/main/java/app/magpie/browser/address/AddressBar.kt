package app.magpie.browser.address

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.spring
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.ContentPasteGo
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.NoEncryption
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Share
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Hero
import app.magpie.browser.browser.Tab
import app.magpie.browser.clipboard.Content
import app.magpie.browser.clipboard.copy
import app.magpie.browser.clipboard.paste
import app.magpie.browser.external.shareUrl
import app.magpie.browser.browser.Panel
import app.magpie.browser.menu.*
import androidx.compose.ui.semantics.*
import app.magpie.browser.settings.Edge
import app.magpie.browser.space.ordinary
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_CORNER
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Count
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.Outline
import app.magpie.browser.theme.host

const val PLACEHOLDER = "Search the web…"
internal const val MAX_SWIPE_DOTS = 7

private const val TEXT_FOLLOW = 0.4f
private const val TEXT_FOLLOW_AT_END = 0.15f
private const val NEXT_ALPHA = 0.55f
private const val OTHER_ALPHA = 0.35f
private const val EDGE_DOT_ALPHA = 0.45f
private const val PRIVATE_BORDER_ALPHA = 0.45f
private val FIELD_DASH = floatArrayOf(10f, 6f)
val BAR_HEIGHT = 58.dp
val FLOATING_GAP = 8.dp
internal val FLOATING_CORNER = 20.dp
internal val FLOATING_INSET = 6.dp
private val FLOATING_FIELD_HEIGHT = 46.dp
private val HINT_MAX_WIDTH = 250.dp

internal fun fieldCorner(floating: Boolean, inset: Dp = FLOATING_INSET): Dp =
    if (floating) (FLOATING_CORNER - inset).coerceAtLeast(CONTROL_CORNER) else CONTROL_CORNER

internal data class DotWindow(val indices: IntRange, val fadeStart: Boolean, val fadeEnd: Boolean)

internal fun dotWindow(total: Int, current: Int, maxVisible: Int = MAX_SWIPE_DOTS): DotWindow {
    if (total <= 0) return DotWindow(IntRange.EMPTY, fadeStart = false, fadeEnd = false)
    if (total <= maxVisible) return DotWindow(0 until total, fadeStart = false, fadeEnd = false)
    val clamped = current.coerceIn(0, total - 1)
    val start = (clamped - maxVisible / 2).coerceIn(0, total - maxVisible)
    val end = start + maxVisible - 1
    return DotWindow(start..end, fadeStart = start > 0, fadeEnd = end < total - 1)
}

private fun page(tab: Tab?): Tab? = tab?.takeUnless { it.blank }

internal fun security(tab: Tab?): Pair<ImageVector, String> {
    val current = page(tab) ?: return Icons.Outlined.Search to "Search"
    if (current.secure) return Icons.Outlined.Lock to "Secure connection"
    if (current.url.startsWith("http:")) return Icons.Outlined.NoEncryption to "Not secure"
    return Icons.Outlined.Search to "Search"
}

private fun Browser.across(swipe: Swipe): Boolean = swipe.axis == Axis.Across && settings.swipeTabs

private fun List<Tab>.destination(index: Int, target: PullTarget): Tab? = when (target) {
    PullTarget.Previous -> getOrNull(index - 1)
    PullTarget.Next -> getOrNull(index + 1)
    PullTarget.New -> null
}

private fun Modifier.fieldBorder(color: Color, dashed: Boolean, corner: Dp): Modifier =
    if (!dashed) {
        border(HAIRLINE, color, RoundedCornerShape(corner))
    } else {
        drawWithContent {
            drawContent()
            val stroke = HAIRLINE.toPx()
            drawRoundRect(
                color = color,
                topLeft = Offset(stroke / 2, stroke / 2),
                size = Size(size.width - stroke, size.height - stroke),
                cornerRadius = CornerRadius(corner.toPx()),
                style = Stroke(stroke, pathEffect = PathEffect.dashPathEffect(FIELD_DASH)),
            )
        }
    }

@Composable
private fun follow(target: Float, swipe: Swipe): Float {
    val spec = if (swipe.axis == null) spring() else snap<Float>()
    val value by animateFloatAsState(target, spec, label = "swipe")
    return value
}

@Composable
private fun ShortcutItem(icon: ImageVector, label: String, onClick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    DropdownMenuItem(
        text = { Text(label, fontSize = 14.sp, color = colors.onSurface, maxLines = 1) },
        leadingIcon = { Icon(icon, contentDescription = null, Modifier.size(18.dp), tint = colors.onSurfaceVariant) },
        onClick = onClick,
    )
}

@Composable
private fun ShortcutMenu(expanded: Boolean, onDismiss: () -> Unit, content: @Composable () -> Unit) {
    val colors = MaterialTheme.colorScheme
    DropdownMenu(
        expanded = expanded,
        onDismissRequest = onDismiss,
        shape = CARD_SHAPE,
        containerColor = colors.surface,
        border = BorderStroke(HAIRLINE, colors.outlineVariant),
    ) {
        content()
    }
}

@Composable
private fun PrivateBadge() {
    val colors = MaterialTheme.colorScheme
    Box(
        Modifier.clip(INNER_SHAPE)
            .background(colors.surface)
            .padding(horizontal = 6.dp, vertical = 2.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            "Private",
            color = colors.onSurface,
            fontSize = 11.sp,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
        )
    }
}

@Composable
private fun SecurityButton(icon: ImageVector, description: String, privateMode: Boolean, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxHeight()
            .clickable(onClickLabel = description, onClick = onClick)
            .padding(horizontal = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Icon(
            icon,
            description,
            Modifier.size(16.dp),
            tint = if (privateMode) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant,
        )
        if (privateMode) PrivateBadge()
    }
}

@Composable
private fun UrlField(browser: Browser, swipe: Swipe, hero: Hero, controller: Controller, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    val context = LocalContext.current
    val haptics = LocalHapticFeedback.current
    val tab = page(browser.tab)
    val privateMode = !browser.space.ordinary
    val (icon, description) = if (privateMode) Icons.Outlined.VisibilityOff to "Private" else security(browser.tab)
    val tabs = browser.spaceTabs
    val origin = browser.tab
    val space = browser.space
    val index = tabs.indexOf(origin)
    val tabThresholdPx = with(LocalDensity.current) { SWIPE_TAB_DISTANCE.toPx() }
    var crossedThreshold by remember { mutableStateOf(false) }
    var menuOpen by remember(space) { mutableStateOf(false) }
    var clipboard by remember(space) { mutableStateOf<String?>(null) }
    val gesture = rememberUpdatedState(
        Gesture(
            onTap = { controller.open(Panel.Typing) },
            onMove = { total ->
                swipe.move(total)
                if (browser.across(swipe)) {
                    val reached = tabPull(index, tabs.size, total.x / tabThresholdPx)?.ready == true
                    if (reached && !crossedThreshold) {
                        haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    }
                    crossedThreshold = reached
                }
                if (swipe.axis == Axis.Vertical) hero.pull(total)
            },
            onRelease = { total, velocity ->
                if (browser.across(swipe) && browser.space == space && browser.tab == origin && tabs == browser.spaceTabs) {
                    val pull = tabPull(index, tabs.size, total.x / tabThresholdPx)
                    if (pull?.ready == true) {
                        val destination = tabs.destination(index, pull.target)
                        if (destination == null) browser.openFromStrip() else browser.select(destination)
                    }
                }
                if (swipe.axis == Axis.Vertical) hero.release(total, velocity)
                crossedThreshold = false
                swipe.reset()
            },
            onLongPress = {
                val clipped = if (privateMode) null else paste(context)
                if (tab != null || clipped != null) {
                    haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                    clipboard = clipped
                    menuOpen = true
                }
            },
        ),
    )
    val follows = if (tabPull(index, tabs.size, swipe.offset.x / tabThresholdPx) != null) TEXT_FOLLOW else TEXT_FOLLOW_AT_END
    val shift = follow(if (browser.across(swipe)) swipe.offset.x * follows else 0f, swipe)
    val borderColor = if (privateMode) colors.onSurface.copy(alpha = PRIVATE_BORDER_ALPHA) else colors.outlineVariant
    val notify: (String) -> Unit = { browser.toast.show(it) }
    val floating = browser.settings.floatingBar
    val corner = fieldCorner(floating)
    val fieldShape = RoundedCornerShape(corner)
    Box(modifier.height(TARGET.dp), contentAlignment = Alignment.Center) {
        Row(
            Modifier.fillMaxWidth()
                .height(if (floating) FLOATING_FIELD_HEIGHT else TARGET.dp)
                .clip(fieldShape)
                .background(colors.surfaceVariant)
                .fieldBorder(borderColor, dashed = privateMode, corner = corner)
                .padding(end = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            SecurityButton(icon, description, privateMode, onClick = { controller.open(if (tab == null) Panel.Typing else Panel.Site) })
            Row(Modifier.weight(1f).fillMaxHeight().gesture(gesture), verticalAlignment = Alignment.CenterVertically) {
                Text(
                    tab?.let { if (browser.settings.layout.fullPath) it.url else host(it.url) } ?: PLACEHOLDER,
                    color = if (tab == null) colors.onSurfaceVariant else colors.onSurface,
                    fontSize = 14.5.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f).graphicsLayer { translationX = shift },
                )
            }
        }
        ShortcutMenu(expanded = menuOpen, onDismiss = { menuOpen = false }) {
            tab?.let { current ->
                ShortcutItem(Icons.Outlined.ContentCopy, "Copy URL") {
                    menuOpen = false
                    copy(context, "Link", current.url, if (privateMode) Content.Secret else Content.Plain)
                    notify("Link copied")
                }
                ShortcutItem(Icons.Outlined.Share, "Share") {
                    menuOpen = false
                    shareUrl(context, current.url)
                }
            }
            clipboard?.let { text ->
                val pasteLabel = if (looksLikeAddress(text)) "Paste and go" else "Paste and search"
                ShortcutItem(Icons.Outlined.ContentPasteGo, pasteLabel) {
                    menuOpen = false
                    browser.load(text)
                }
            }
        }
    }
}

@Composable
private fun Tool(controller: Controller, button: Button, menu: @Composable () -> Unit) {
    val browser = controller.browser
    val threshold = with(LocalDensity.current) { 32.dp.toPx() }
    val edge = browser.settings.menuEdge
    val tap = button.tap
    val hold = button.hold?.let { action -> { controller.run(action) } }
    val gesture = rememberUpdatedState(Gesture(
        onTap = { controller.run(tap) },
        onLongPress = hold,
        onMove = {},
        onRelease = { total, _ ->
            if (inward(edge, total.x, total.y, threshold)) button.inward?.let(controller::run)
        },
    ))
    val enabled = controller.enabled(tap)
    val colors = MaterialTheme.colorScheme
    val tint = when {
        !enabled -> colors.outline
        controller.checked(tap) == true -> colors.primary
        else -> colors.onSurface
    }
    Box(
        Modifier.size(TARGET.dp).gesture(gesture).semantics(mergeDescendants = true) {
            contentDescription = controller.label(tap)
            onClick { controller.run(tap); enabled }
            if (hold != null) onLongClick(button.hold.label) { hold(); true }
            button.inward?.let { customActions = listOf(CustomAccessibilityAction(it.label) { controller.run(it); true }) }
        },
        contentAlignment = Alignment.Center,
    ) {
        ToolbarIcon(browser, tap, controller.icon(tap), tint)
        if (tap == Command.Menu) menu()
    }
}

@Composable
internal fun ToolbarIcon(browser: Browser, tap: Command, icon: ImageVector = tap.icon, tint: Color = MaterialTheme.colorScheme.onSurface) {
    if (tap == Command.Tabs) {
        CompositionLocalProvider(LocalContentColor provides tint) {
            Count(browser.spaceTabs.size, if (browser.space.ordinary) Outline.Solid else Outline.Dashed)
        }
    } else Icon(icon, null, Modifier.size(22.dp), tint)
}

@Composable
internal fun ToolbarFrame(
    layout: Layout,
    buttons: List<Button>,
    lower: Boolean,
    gap: (@Composable () -> Unit)? = null,
    slot: @Composable (Button, Modifier) -> Unit,
) {
    val floating = layout.floatingBar
    val top = !lower && layout.placement.edge == Edge.Top
    val colors = MaterialTheme.colorScheme
    val shape = RoundedCornerShape(FLOATING_CORNER)
    val frame = if (!floating) Modifier.fillMaxWidth() else Modifier
        .padding(horizontal = 12.dp).padding(top = if (top) FLOATING_GAP else 0.dp, bottom = if (top) 0.dp else FLOATING_GAP)
        .widthIn(max = 720.dp).fillMaxWidth().clip(shape).background(colors.surface)
        .border(HAIRLINE, colors.outlineVariant, shape).padding(vertical = 5.dp)
    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        Column(frame, verticalArrangement = Arrangement.spacedBy(if (floating) 4.dp else 0.dp)) {
            if (!lower) {
                val row = if (layout.placement.separate) buttons.filter { it.tap == Command.Address } else buttons
                ToolbarRow(row, floating, if (layout.placement.separate) null else gap, slot)
            }
            if (lower || layout.placement == Placement.TwoRow) ToolbarRow(buttons.filterNot { it.tap == Command.Address }, floating, gap, slot)
        }
    }
}

@Composable
private fun ToolbarRow(buttons: List<Button>, floating: Boolean, gap: (@Composable () -> Unit)?, slot: @Composable (Button, Modifier) -> Unit) {
    Row(
        Modifier.fillMaxWidth().heightIn(min = if (floating) TARGET.dp else BAR_HEIGHT).padding(horizontal = if (floating) FLOATING_INSET else 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceEvenly,
    ) {
        buttons.forEach {
            if (it == buttons.last() && it.tap == Command.Menu) gap?.invoke()
            slot(it, if (it.tap == Command.Address) Modifier.weight(1f) else Modifier.size(TARGET.dp))
        }
        if (buttons.lastOrNull()?.tap != Command.Menu) gap?.invoke()
    }
}

@Composable
fun AddressBar(controller: Controller, swipe: Swipe, hero: Hero, width: Int, lower: Boolean, menu: @Composable () -> Unit) {
    val browser = controller.browser
    val layout = browser.settings.layout
    ToolbarFrame(layout, layout.visible(width, !browser.space.ordinary), lower) { button, modifier ->
        if (button.tap == Command.Address) UrlField(browser, swipe, hero, controller, modifier) else Tool(controller, button, menu)
    }
}

private fun hint(browser: Browser, swipe: Swipe, thresholdPx: Float): Pair<String, Tab?> {
    val tabs = browser.spaceTabs
    val index = tabs.indexOf(browser.tab)
    val pull = tabPull(index, tabs.size, swipe.offset.x / thresholdPx) ?: return "No more tabs" to null
    val target = tabs.destination(index, pull.target) ?: return "+ New tab" to null
    return (if (swipe.offset.x > 0) "‹  ${target.label}" else "${target.label}  ›") to target
}

@Composable
private fun Dots(browser: Browser, target: Tab?) {
    val colors = MaterialTheme.colorScheme
    val tabs = browser.spaceTabs
    val current = tabs.indexOf(browser.tab).coerceAtLeast(0)
    val window = dotWindow(tabs.size, current)
    Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
        for (index in window.indices) {
            val tab = tabs[index]
            val edgeFade = (window.fadeStart && index == window.indices.first) || (window.fadeEnd && index == window.indices.last)
            val baseColor = when (tab) {
                browser.tab -> colors.onSurface
                target -> colors.onSurface.copy(alpha = NEXT_ALPHA)
                else -> colors.onSurfaceVariant.copy(alpha = OTHER_ALPHA)
            }
            val color = if (edgeFade) baseColor.copy(alpha = baseColor.alpha * EDGE_DOT_ALPHA) else baseColor
            val width = if (edgeFade) 7.dp else 12.dp
            Box(Modifier.size(width, 3.dp).clip(CircleShape).background(color))
        }
    }
}

@Composable
fun SwipeHint(browser: Browser, swipe: Swipe, modifier: Modifier) {
    if (!browser.across(swipe)) return
    val (label, target) = hint(browser, swipe, with(LocalDensity.current) { SWIPE_TAB_DISTANCE.toPx() })
    Surface(
        modifier.padding(bottom = 10.dp).widthIn(max = HINT_MAX_WIDTH),
        shape = CONTROL_SHAPE,
        border = BorderStroke(HAIRLINE, MaterialTheme.colorScheme.outlineVariant),
        shadowElevation = 6.dp,
    ) {
        Column(Modifier.padding(horizontal = 12.dp, vertical = 7.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(label, fontSize = 12.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Box(Modifier.padding(top = 6.dp)) { Dots(browser, target) }
        }
    }
}
