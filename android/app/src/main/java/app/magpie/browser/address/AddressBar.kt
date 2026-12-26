package app.magpie.browser.address

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.spring
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.ContentPasteGo
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Menu
import androidx.compose.material.icons.outlined.NoEncryption
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Share
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Hero
import app.magpie.browser.browser.PROGRESS_DONE
import app.magpie.browser.browser.Tab
import app.magpie.browser.clipboard.Content
import app.magpie.browser.clipboard.copy
import app.magpie.browser.clipboard.paste
import app.magpie.browser.external.shareUrl
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.space.Profile
import app.magpie.browser.theme.CARD_MARGIN
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_CORNER
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Count
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.Outline
import app.magpie.browser.theme.host

const val PLACEHOLDER = "Search or type URL"
internal const val MAX_SWIPE_DOTS = 7

private const val TEXT_FOLLOW = 0.4f
private const val TEXT_FOLLOW_AT_END = 0.15f
private const val NEXT_ALPHA = 0.55f
private const val OTHER_ALPHA = 0.35f
private const val EDGE_DOT_ALPHA = 0.45f
private const val PRIVATE_BORDER_ALPHA = 0.45f
private val FIELD_DASH = floatArrayOf(10f, 6f)
private val BAR_HEIGHT = 58.dp
private val FIELD_HEIGHT = 44.dp
private val ACTION_EDGE = 8.dp
private val ACTION_GAP = 8.dp
private val HINT_MAX_WIDTH = 250.dp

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

private fun security(tab: Tab?): Pair<ImageVector, String> {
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

private fun Modifier.fieldBorder(color: Color, dashed: Boolean): Modifier =
    if (!dashed) {
        border(HAIRLINE, color, CONTROL_SHAPE)
    } else {
        drawWithContent {
            drawContent()
            val stroke = HAIRLINE.toPx()
            drawRoundRect(
                color = color,
                topLeft = Offset(stroke / 2, stroke / 2),
                size = Size(size.width - stroke, size.height - stroke),
                cornerRadius = CornerRadius(CONTROL_CORNER.toPx()),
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
private fun ReloadButton(tab: Tab) {
    val loading = tab.progress < PROGRESS_DONE
    IconButton(
        onClick = { if (loading) tab.session.stop() else tab.reload() },
        modifier = Modifier.size(FIELD_HEIGHT),
        shape = CONTROL_SHAPE,
    ) {
        Icon(
            if (loading) Icons.Outlined.Close else Icons.Outlined.Refresh,
            contentDescription = if (loading) "Stop" else "Reload",
            Modifier.size(18.dp),
            tint = MaterialTheme.colorScheme.onSurface,
        )
    }
}

@Composable
private fun MenuButton(onClick: () -> Unit, menu: @Composable () -> Unit) {
    Box(Modifier.fillMaxHeight(), contentAlignment = Alignment.Center) {
        IconButton(onClick = onClick, modifier = Modifier.size(FIELD_HEIGHT), shape = CONTROL_SHAPE) {
            Icon(Icons.Outlined.Menu, contentDescription = "Menu", Modifier.size(22.dp), tint = MaterialTheme.colorScheme.onSurface)
        }
        menu()
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun TabsButton(browser: Browser, hero: Hero, actions: Actions) {
    val haptics = LocalHapticFeedback.current
    val outline = if (browser.space.profile == Profile.Private) Outline.Dashed else Outline.Solid
    var menuOpen by remember { mutableStateOf(false) }
    val closeMenu = { menuOpen = false }
    Box {
        Box(
            Modifier.size(FIELD_HEIGHT)
                .clip(CONTROL_SHAPE)
                .combinedClickable(
                    onClick = hero::open,
                    onLongClick = {
                        haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                        menuOpen = true
                    },
                ),
            contentAlignment = Alignment.Center,
        ) {
            Count(browser.spaceTabs.size, outline)
        }
        ShortcutMenu(expanded = menuOpen, onDismiss = closeMenu) {
            ShortcutItem(Icons.Outlined.Add, "New tab") {
                closeMenu()
                (actions.onNewTab ?: { browser.open() }).invoke()
            }
            ShortcutItem(Icons.Outlined.VisibilityOff, "New private tab") {
                closeMenu()
                (actions.onNewPrivateTab ?: { browser.openPrivate() }).invoke()
            }
            browser.tab?.let { active ->
                ShortcutItem(Icons.Outlined.Close, "Close tab") {
                    closeMenu()
                    (actions.onCloseTab ?: { browser.close(active) }).invoke()
                }
            }
        }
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
            .padding(start = 12.dp, end = 8.dp),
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
private fun UrlField(browser: Browser, swipe: Swipe, hero: Hero, actions: Actions, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    val context = LocalContext.current
    val haptics = LocalHapticFeedback.current
    val tab = page(browser.tab)
    val privateMode = browser.space.profile == Profile.Private
    val (icon, description) = if (privateMode) Icons.Outlined.VisibilityOff to "Private" else security(browser.tab)
    val tabs = browser.spaceTabs
    val origin = browser.tab
    val space = browser.space
    val index = tabs.indexOf(origin)
    val tabThresholdPx = with(LocalDensity.current) { SWIPE_TAB_DISTANCE.toPx() }
    var crossedThreshold by remember { mutableStateOf(false) }
    var menuOpen by remember { mutableStateOf(false) }
    var clipboard by remember { mutableStateOf<String?>(null) }
    val gesture = rememberUpdatedState(
        Gesture(
            onTap = actions.onType,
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
                val clipped = paste(context)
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
    val notify: (String) -> Unit = actions.onMessage ?: { browser.toast.show(it) }
    Box(modifier) {
        Row(
            Modifier.fillMaxWidth()
                .height(FIELD_HEIGHT)
                .clip(CONTROL_SHAPE)
                .background(colors.surfaceVariant)
                .fieldBorder(borderColor, dashed = privateMode)
                .padding(end = if (tab == null) 8.dp else 0.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            SecurityButton(icon, description, privateMode, onClick = if (tab == null) actions.onType else actions.onSite)
            Row(Modifier.weight(1f).fillMaxHeight().gesture(gesture), verticalAlignment = Alignment.CenterVertically) {
                Text(
                    tab?.let { host(it.url) } ?: PLACEHOLDER,
                    color = if (tab == null) colors.onSurfaceVariant else colors.onSurface,
                    fontSize = 14.5.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f).graphicsLayer { translationX = shift },
                )
            }
            tab?.let { ReloadButton(it) }
        }
        ShortcutMenu(expanded = menuOpen, onDismiss = { menuOpen = false }) {
            tab?.let { current ->
                ShortcutItem(Icons.Outlined.ContentCopy, "Copy URL") {
                    menuOpen = false
                    copy(context, "Link", current.url, Content.Plain)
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

class Actions(
    val onType: () -> Unit,
    val onSite: () -> Unit,
    val onMenu: () -> Unit,
    val onNewTab: (() -> Unit)? = null,
    val onNewPrivateTab: (() -> Unit)? = null,
    val onCloseTab: (() -> Unit)? = null,
    val onMessage: ((String) -> Unit)? = null,
)

@Composable
fun AddressBar(browser: Browser, swipe: Swipe, hero: Hero, actions: Actions, menu: @Composable () -> Unit) {
    val left = browser.settings.menuSide == MenuSide.Left
    Row(
        Modifier.fillMaxWidth()
            .height(BAR_HEIGHT)
            .padding(start = if (left) ACTION_EDGE else CARD_MARGIN, end = if (left) CARD_MARGIN else ACTION_EDGE),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(ACTION_GAP),
    ) {
        if (left) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                MenuButton(actions.onMenu, menu)
                TabsButton(browser, hero, actions)
            }
            UrlField(browser, swipe, hero, actions, Modifier.weight(1f))
        } else {
            UrlField(browser, swipe, hero, actions, Modifier.weight(1f))
            Row(verticalAlignment = Alignment.CenterVertically) {
                TabsButton(browser, hero, actions)
                MenuButton(actions.onMenu, menu)
            }
        }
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
