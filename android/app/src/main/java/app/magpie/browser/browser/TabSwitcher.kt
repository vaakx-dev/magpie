package app.magpie.browser.browser

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.DriveFileMove
import androidx.compose.material.icons.automirrored.outlined.Undo
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.AddToPhotos
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.CheckCircleOutline
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.DeleteSweep
import androidx.compose.material.icons.outlined.GridView
import androidx.compose.material.icons.outlined.MoreVert
import androidx.compose.material.icons.outlined.PushPin
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.GraphicsLayerScope
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import androidx.compose.ui.unit.sp
import app.magpie.browser.favicon.Favicon
import app.magpie.browser.menu.Divider
import app.magpie.browser.menu.Floating
import app.magpie.browser.menu.Item
import app.magpie.browser.privacy.Secret
import app.magpie.browser.settings.ConfirmClearBrowsingData
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import app.magpie.browser.space.SpaceDialog
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Confirmation
import app.magpie.browser.theme.Count
import app.magpie.browser.theme.Dialog
import app.magpie.browser.theme.Entry
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.LocalUiTokens
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.SearchBox
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.bare
import app.magpie.browser.theme.selectedSurface
import app.magpie.browser.theme.tabCount
import kotlinx.coroutines.launch
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlin.math.sign

private enum class Mode(val search: String) { Tabs("Search your tabs"), Spaces("Search your spaces"), Private("Search your tabs") }

private const val MAX_SWIPE_FADE = 0.7f
private const val SPACE_MARKS = 5
private const val SETTLE_SCALE = 1.02f
private const val MUTED_ALPHA = 0.6f
private val PREVIEW_CORNER = 8.dp
private val CARD_HEIGHT = 238.dp
private val SPACE_CARD_HEIGHT = 128.dp
private val CLOSE_DISTANCE = 90.dp
private val FLING_CLOSE_VELOCITY = 600.dp
private val FADE_DISTANCE = 300.dp
private val THROW_DISTANCE = 400.dp
private val ACTIVE_CARD_BORDER = 1.5.dp
private val CLOSE_HIT_TARGET = 44.dp
private const val FLING_DISTANCE_FRACTION = 0.35f

private fun Tab.matches(query: String): Boolean = title.contains(query, ignoreCase = true) || url.contains(query, ignoreCase = true)

@Composable
private fun Check(selected: Boolean) {
    val colors = MaterialTheme.colorScheme
    Box(
        Modifier.padding(end = 8.dp)
            .size(20.dp)
            .clip(INNER_SHAPE)
            .background(if (selected) colors.onSurface else colors.surfaceVariant)
            .border(HAIRLINE, if (selected) Color.Transparent else colors.outlineVariant, INNER_SHAPE),
        contentAlignment = Alignment.Center,
    ) {
        if (selected) Icon(Icons.Outlined.Check, "Selected", Modifier.size(14.dp), tint = colors.surface)
    }
}

@Composable
private fun Preview(tab: Tab, modifier: Modifier) {
    LaunchedEffect(tab.key, tab.preview) {
        if (tab.preview == null) tab.loadPreview()
    }
    Box(modifier.background(MaterialTheme.colorScheme.surfaceVariant), contentAlignment = Alignment.Center) {
        when (val preview = tab.preview) {
            null -> Column(
                modifier = Modifier.padding(horizontal = 12.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Favicon(tab.url, 40.dp, tab.retention)
                val host = bare(tab.url)
                if (host.isNotEmpty()) {
                    Text(
                        host,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        fontSize = 11.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            else -> Image(preview, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop, alignment = Alignment.TopCenter)
        }
    }
}

@Composable
private fun Modifier.landing(tab: Tab, hero: Hero, active: Boolean): Modifier = onGloballyPositioned { hero.place(tab, it.bounds()) }
    .graphicsLayer { alpha = if (active && hero.flying) 0f else 1f }
    .clip(CONTROL_SHAPE)

private fun GraphicsLayerScope.settle(hero: Hero, active: Boolean) {
    alpha *= hero.progress
    if (active) return
    scaleX = lerp(SETTLE_SCALE, 1f, hero.progress)
    scaleY = scaleX
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun TabCard(
    tab: Tab,
    hero: Hero,
    active: Boolean,
    selected: Boolean?,
    canMoveToSpace: Boolean,
    modifier: Modifier = Modifier,
    onTap: () -> Unit,
    onPin: () -> Unit,
    onMoveToSpace: () -> Unit,
    onClose: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val density = LocalDensity.current
    val haptics = LocalHapticFeedback.current
    val scope = rememberCoroutineScope()
    val offset = remember { Animatable(0f) }
    val closePx = with(density) { CLOSE_DISTANCE.toPx() }
    val flingClosePx = with(density) { FLING_CLOSE_VELOCITY.toPx() }
    val fadePx = with(density) { FADE_DISTANCE.toPx() }
    val throwPx = with(density) { THROW_DISTANCE.toPx() }
    var crossedClose by remember { mutableStateOf(false) }
    val drag = rememberDraggableState { delta ->
        val next = offset.value + delta
        val reached = abs(next) >= closePx
        if (reached && !crossedClose) haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
        crossedClose = reached
        scope.launch { offset.snapTo(next) }
    }
    val activeCard = active && selected == null
    val header = if (activeCard) colors.surfaceVariant else colors.surface
    val ink = colors.onSurface
    var cardMenu by remember { mutableStateOf(false) }
    DisposableEffect(tab) { onDispose { hero.forget(tab) } }
    Box(modifier) {
        Column(
            Modifier.height(CARD_HEIGHT)
                .graphicsLayer {
                    translationX = offset.value
                    alpha = 1f - (abs(offset.value) / fadePx).coerceAtMost(MAX_SWIPE_FADE)
                    settle(hero, active)
                }
                .draggable(
                    drag,
                    Orientation.Horizontal,
                    enabled = selected == null && !tab.pinned,
                    onDragStopped = { velocity ->
                        val flung = abs(velocity) >= flingClosePx &&
                            sign(velocity) == sign(offset.value) &&
                            abs(offset.value) >= closePx * FLING_DISTANCE_FRACTION
                        if (abs(offset.value) < closePx && !flung) {
                            crossedClose = false
                            offset.animateTo(0f)
                            return@draggable
                        }
                        val direction = if (offset.value != 0f) sign(offset.value) else sign(velocity)
                        offset.animateTo(direction * throwPx)
                        onClose()
                    },
                )
                .clip(CARD_SHAPE)
                .background(colors.surface)
                .border(if (activeCard) ACTIVE_CARD_BORDER else HAIRLINE, if (activeCard) colors.onSurface else colors.outlineVariant, CARD_SHAPE)
                .combinedClickable(
                    onClick = onTap,
                    onLongClick = {
                        if (selected == null) {
                            haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                            cardMenu = true
                        }
                    },
                ),
        ) {
            Row(
                Modifier.height(CLOSE_HIT_TARGET).fillMaxWidth().background(header).padding(start = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Favicon(tab.url, 20.dp, tab.retention)
                if (tab.pinned) {
                    Icon(
                        Icons.Outlined.PushPin,
                        contentDescription = "Pinned",
                        modifier = Modifier.padding(start = 6.dp).size(14.dp),
                        tint = ink,
                    )
                }
                Text(
                    tab.label,
                    Modifier.weight(1f).padding(start = 8.dp, end = 2.dp),
                    color = ink,
                    fontSize = 12.5.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                when (selected) {
                    null -> IconButton(onClick = onClose, modifier = Modifier.size(CLOSE_HIT_TARGET), shape = CONTROL_SHAPE) {
                        Icon(Icons.Outlined.Close, "Close tab", Modifier.size(16.dp), tint = ink)
                    }
                    else -> Check(selected)
                }
            }
            Preview(tab, Modifier.weight(1f).fillMaxWidth().padding(start = 4.dp, end = 4.dp, bottom = 4.dp).landing(tab, hero, active))
        }
        DropdownMenu(
            expanded = cardMenu,
            onDismissRequest = { cardMenu = false },
            shape = CARD_SHAPE,
            containerColor = colors.surface,
            tonalElevation = 0.dp,
        ) {
            DropdownMenuItem(
                text = { Text(if (tab.pinned) "Unpin tab" else "Pin tab") },
                leadingIcon = { Icon(Icons.Outlined.PushPin, contentDescription = null) },
                onClick = {
                    cardMenu = false
                    onPin()
                },
            )
            if (canMoveToSpace) {
                DropdownMenuItem(
                    text = { Text("Move to space…") },
                    leadingIcon = { Icon(Icons.AutoMirrored.Outlined.DriveFileMove, contentDescription = null) },
                    onClick = {
                        cardMenu = false
                        onMoveToSpace()
                    },
                )
            }
            DropdownMenuItem(
                text = { Text("Close tab") },
                leadingIcon = { Icon(Icons.Outlined.Close, contentDescription = null) },
                onClick = {
                    cardMenu = false
                    onClose()
                },
            )
        }
    }
}

private fun Modifier.flight(tab: Tab, hero: Hero, cornerPx: Float): Modifier = layout { measurable, constraints ->
    val bounds = hero.flight(tab)
    val placeable = measurable.measure(Constraints.fixed(bounds.width.roundToInt(), bounds.height.roundToInt()))
    layout(constraints.maxWidth, constraints.maxHeight) { placeable.place(bounds.left.roundToInt(), bounds.top.roundToInt()) }
}.graphicsLayer {
    alpha = if (hero.flying) 1f else 0f
    shape = RoundedCornerShape(cornerPx * hero.progress)
    clip = true
}

@Composable
private fun Ghost(tab: Tab, hero: Hero) {
    val cornerPx = with(LocalDensity.current) { PREVIEW_CORNER.toPx() }
    Preview(tab, Modifier.flight(tab, hero, cornerPx))
}

private fun DrawScope.backdrop(color: Color, hero: Hero) {
    drawRect(color, alpha = hero.dockAlpha)
    drawRect(color, hero.page.topLeft, hero.page.size)
}

@Composable
private fun SpaceCard(space: Space, tabs: List<Tab>, active: Boolean, modifier: Modifier = Modifier, onPick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val (fill, ink) = if (active) colors.onSurface to colors.surface else colors.surface to colors.onSurface
    Column(
        modifier.height(SPACE_CARD_HEIGHT)
            .clip(CARD_SHAPE)
            .background(fill)
            .border(HAIRLINE, if (active) colors.onSurface else colors.outlineVariant, CARD_SHAPE)
            .clickable(onClick = onPick)
            .padding(12.dp),
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        Column {
            Text(space.name, color = ink, fontSize = 14.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(tabCount(tabs.size), color = ink.copy(alpha = MUTED_ALPHA), fontSize = 12.sp)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) { tabs.take(SPACE_MARKS).forEach { Favicon(it.url, 22.dp, it.retention) } }
    }
}

@Composable
private fun NewSpaceCard(onCreate: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Column(
        Modifier.height(SPACE_CARD_HEIGHT)
            .fillMaxWidth()
            .clip(CARD_SHAPE)
            .background(colors.surface)
            .border(HAIRLINE, colors.outlineVariant, CARD_SHAPE)
            .clickable(onClick = onCreate),
        verticalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Icon(Icons.Outlined.AddToPhotos, null, tint = colors.onSurfaceVariant)
        Text("New space", color = colors.onSurfaceVariant, fontSize = 13.sp)
    }
}

@Composable
private fun Segment(on: Boolean, description: String, onClick: () -> Unit, content: @Composable () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Box(
        Modifier.sizeIn(minWidth = 42.dp, minHeight = 34.dp)
            .then(if (on) Modifier.shadow(1.dp, INNER_SHAPE) else Modifier)
            .clip(INNER_SHAPE)
            .background(if (on) colors.selectedSurface else Color.Transparent)
            .clickable(onClickLabel = description, onClick = onClick)
            .padding(horizontal = 8.dp),
        contentAlignment = Alignment.Center,
    ) {
        CompositionLocalProvider(LocalContentColor provides if (on) colors.onSurface else colors.onSurfaceVariant, content = content)
    }
}

@Composable
private fun Segments(mode: Mode, tabCount: Int, onPick: (Mode) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Row(
        Modifier.clip(CONTROL_SHAPE)
            .background(colors.surfaceVariant)
            .border(HAIRLINE, tokens.hairline, CONTROL_SHAPE)
            .padding(2.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        Segment(mode == Mode.Tabs, "Tabs", { onPick(Mode.Tabs) }) { Count(tabCount) }
        Segment(mode == Mode.Spaces, "Spaces", { onPick(Mode.Spaces) }) { Icon(Icons.Outlined.GridView, "Spaces", Modifier.size(20.dp)) }
        Segment(mode == Mode.Private, "Private", { onPick(Mode.Private) }) { Icon(Icons.Outlined.VisibilityOff, "Private", Modifier.size(20.dp)) }
    }
}

@Composable
private fun Plus(onClick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Box(
        Modifier.size(52.dp, 40.dp).clip(CONTROL_SHAPE).background(colors.onSurface).clickable(onClickLabel = "New tab", onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(Icons.Outlined.Add, "New tab", Modifier.size(22.dp), tint = tokens.onInk)
    }
}

@Composable
private fun SwitcherHeader(switcher: Switcher) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    val countLabel = when (switcher.mode) {
        Mode.Spaces -> "${switcher.browser.spaces.saved.size} spaces"
        Mode.Tabs, Mode.Private -> tabCount(switcher.tabs.size)
    }
    Column {
        Row(
            Modifier.fillMaxWidth().height(42.dp).padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            when (switcher.mode) {
                Mode.Private -> Row(
                    Modifier
                        .clip(INNER_SHAPE)
                        .background(colors.surfaceVariant)
                        .padding(horizontal = 8.dp, vertical = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(Icons.Outlined.VisibilityOff, contentDescription = null, modifier = Modifier.size(14.dp), tint = colors.onSurface)
                    Text("Private", color = colors.onSurface, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                }
                Mode.Spaces -> Text("Spaces", color = colors.onSurface, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
                Mode.Tabs -> Text(
                    switcher.space.name,
                    color = colors.onSurface,
                    fontSize = 15.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f).padding(end = 12.dp),
                )
            }
            Text(
                countLabel,
                color = colors.onSurfaceVariant,
                style = MaterialTheme.typography.labelMedium.copy(fontFeatureSettings = "tnum"),
            )
        }
        HorizontalDivider(thickness = HAIRLINE, color = tokens.hairline)
    }
}

@Composable
private fun SelectBar(count: Int, onDone: () -> Unit, onClose: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Row(Modifier.fillMaxWidth().height(52.dp).padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        IconButton(onClick = onDone, shape = CONTROL_SHAPE) { Icon(Icons.Outlined.Close, "Done", tint = colors.onSurface) }
        Text(
            "$count selected",
            Modifier.weight(1f),
            style = MaterialTheme.typography.titleSmall.copy(fontSize = 15.sp, fontWeight = FontWeight.SemiBold, fontFeatureSettings = "tnum"),
        )
        Box(
            Modifier.height(36.dp).clip(CONTROL_SHAPE).background(colors.onSurface.copy(alpha = if (count > 0) 1f else 0.35f))
                .clickable(enabled = count > 0, onClick = onClose).padding(horizontal = 14.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text("Close", color = tokens.onInk, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

private class Switcher(val browser: Browser) {
    var mode by mutableStateOf(if (browser.space.profile == Profile.Private) Mode.Private else Mode.Tabs)
    var query by mutableStateOf("")
    var selection by mutableStateOf<Set<Long>?>(null)
    var menu by mutableStateOf(false)
    var creating by mutableStateOf(false)
    var clearing by mutableStateOf(false)
    var closingAll by mutableStateOf(false)
    var moving by mutableStateOf<Tab?>(null)

    val space: Space get() = browser.space.takeUnless { it.profile == Profile.Private } ?: browser.spaces.saved.first()

    val tabs: List<Tab> get() = when (mode) {
        Mode.Private -> browser.tabs.filter { it.space.profile == Profile.Private }.sortedByDescending(Tab::pinned)
        Mode.Tabs, Mode.Spaces -> browser.tabs.filter { it.space == space }.sortedByDescending(Tab::pinned)
    }

    fun tabsIn(space: Space): List<Tab> = browser.tabs.filter { it.space == space }

    fun pick(mode: Mode) {
        this.mode = mode
        selection = null
        if (mode == Mode.Tabs && browser.space.profile == Profile.Private) browser.switch(space)
    }

    fun select() {
        if (mode == Mode.Spaces) mode = Mode.Tabs
        selection = emptySet()
    }

    fun mark(tab: Tab) {
        val chosen = selection ?: return
        selection = if (tab.id in chosen) chosen - tab.id else chosen + tab.id
    }

    fun closeSelected() {
        val chosen = selection ?: return
        browser.close(browser.tabs.filter { it.id in chosen })
        selection = null
    }

    fun open(): Tab = if (mode == Mode.Private) browser.openPrivate() else browser.open(space)
}

@Composable
private fun SwitcherMenu(switcher: Switcher, onSettings: () -> Unit, onDismiss: () -> Unit) {
    val browser = switcher.browser
    val choose = { action: () -> Unit ->
        switcher.menu = false
        action()
    }
    val openTab = { open: () -> Tab ->
        choose { open() }
        onDismiss()
    }
    Floating(browser.settings.menuSide, Edge.Bottom, onDismiss = { switcher.menu = false }) {
        Item(Icons.Outlined.Add, "New tab", onClick = { openTab { browser.open(switcher.space) } })
        Item(Icons.Outlined.VisibilityOff, "New private tab", onClick = { openTab(browser::openPrivate) })
        if (browser.closed.hasClosed) {
            val label = if (browser.closed.lastBatchSize > 1) "Reopen closed tabs" else "Reopen closed tab"
            Item(Icons.AutoMirrored.Outlined.Undo, label, onClick = {
                choose(browser::undo)
                onDismiss()
            })
        }
        Item(Icons.Outlined.AddToPhotos, "New space", onClick = { choose { switcher.creating = true } })
        Divider()
        Item(Icons.Outlined.Close, "Close all tabs", onClick = { choose { switcher.closingAll = true } }.takeIf { switcher.tabs.isNotEmpty() })
        Item(Icons.Outlined.CheckCircleOutline, "Select tabs", onClick = { choose(switcher::select) })
        Divider()
        Item(Icons.Outlined.DeleteSweep, "Delete browsing data", onClick = { choose { switcher.clearing = true } })
        Item(Icons.Outlined.Settings, "Settings", onClick = { choose(onSettings) })
    }
}

@Composable
private fun Toolbar(switcher: Switcher, onSettings: () -> Unit, onDismiss: () -> Unit) {
    val (menuEdge, segmentsEdge) = when (switcher.browser.settings.menuSide) {
        MenuSide.Left -> Alignment.CenterStart to Alignment.CenterEnd
        MenuSide.Right -> Alignment.CenterEnd to Alignment.CenterStart
    }
    Box(Modifier.fillMaxWidth().height(54.dp).padding(horizontal = 12.dp)) {
        Box(Modifier.align(segmentsEdge)) { Segments(switcher.mode, switcher.tabsIn(switcher.space).size, switcher::pick) }
        Box(Modifier.align(Alignment.Center)) {
            Plus {
                switcher.open()
                onDismiss()
            }
        }
        Box(Modifier.fillMaxHeight().align(menuEdge), contentAlignment = Alignment.Center) {
            IconButton(onClick = { switcher.menu = true }, shape = CONTROL_SHAPE) {
                Icon(Icons.Outlined.MoreVert, "More", tint = MaterialTheme.colorScheme.onSurface)
            }
            if (switcher.menu) SwitcherMenu(switcher, onSettings, onDismiss)
        }
    }
}

@Composable
private fun Grid(switcher: Switcher, hero: Hero, modifier: Modifier) {
    val browser = switcher.browser
    val query = switcher.query.trim()
    val grid = rememberLazyGridState(initialFirstVisibleItemIndex = switcher.tabs.indexOf(browser.tab).coerceAtLeast(0))
    LazyVerticalGrid(
        GridCells.Fixed(2),
        modifier,
        grid,
        contentPadding = PaddingValues(12.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        if (switcher.mode == Mode.Spaces) {
            items(browser.spaces.saved.filter { it.name.contains(query, ignoreCase = true) }, key = Space::id) { space ->
                SpaceCard(space, switcher.tabsIn(space), space == switcher.space, modifier = Modifier.animateItem()) {
                    browser.switch(space)
                    switcher.pick(Mode.Tabs)
                }
            }
            item { NewSpaceCard { switcher.creating = true } }
            return@LazyVerticalGrid
        }
        val shown = switcher.tabs.filter { it.matches(query) }
        if (shown.isEmpty()) item(span = { GridItemSpan(maxLineSpan) }) { Note(empty(switcher, query)) }
        items(shown, key = Tab::id) { tab ->
            val selected = switcher.selection?.let { tab.id in it }
            val canMove = tab.space != Space.PRIVATE && browser.spaces.saved.size > 1
            TabCard(
                tab,
                hero,
                active = tab == browser.tab,
                selected = selected,
                canMoveToSpace = canMove,
                modifier = Modifier.animateItem(),
                onTap = {
                    if (selected != null) {
                        switcher.mark(tab)
                        return@TabCard
                    }
                    hero.enter(tab)
                },
                onPin = { browser.togglePin(tab) },
                onMoveToSpace = { switcher.moving = tab },
                onClose = { browser.close(tab) },
            )
        }
    }
}

private fun empty(switcher: Switcher, query: String): String = when {
    query.isNotEmpty() -> "No matching tabs"
    switcher.mode == Mode.Private -> "No private tabs. Private tabs aren't kept in history and close when you leave."
    else -> "No tabs in ${switcher.space.name}. Tap + to open one."
}

@Composable
private fun ConfirmCloseAll(switcher: Switcher) {
    val tabs = switcher.tabs
    val place = if (switcher.mode == Mode.Private) "Private" else switcher.space.name
    Confirmation(
        "Close all tabs?",
        "Closes ${tabCount(tabs.size)} in $place.",
        "Close all",
        onConfirm = {
            switcher.browser.close(tabs)
            switcher.closingAll = false
        },
        onDismiss = { switcher.closingAll = false },
    )
}

@Composable
fun TabSwitcher(browser: Browser, hero: Hero, notices: @Composable BoxScope.() -> Unit, onSettings: () -> Unit) {
    val switcher = remember(browser) { Switcher(browser) }
    val background = MaterialTheme.colorScheme.background
    if (switcher.mode == Mode.Private) Secret()
    BackHandler { if (switcher.selection != null) switcher.selection = null else hero.zoomTo(Side.Page) }
    Box(Modifier.fillMaxSize().drawBehind { backdrop(background, hero) }.pointerInput(Unit) {}) {
        Column(Modifier.fillMaxSize().systemBarsPadding().imePadding()) {
            when (val chosen = switcher.selection) {
                null -> SwitcherHeader(switcher)
                else -> SelectBar(chosen.size, onDone = { switcher.selection = null }, onClose = switcher::closeSelected)
            }
            Box(Modifier.weight(1f)) {
                Grid(switcher, hero, Modifier.fillMaxSize())
                notices()
            }
            Column(Modifier.graphicsLayer { alpha = hero.dockAlpha; translationY = hero.dockShift }) {
                Toolbar(switcher, onSettings, onDismiss = hero::hide)
                SearchBox(switcher.query, switcher.mode.search, { switcher.query = it }, Modifier.padding(start = 12.dp, end = 12.dp, bottom = 12.dp, top = 2.dp))
            }
        }
        browser.tab?.let { Ghost(it, hero) }
    }
    switcher.moving?.let { tab ->
        val destinations = browser.spaces.saved.filter { it != tab.space }
        Dialog("Move to space", onDismiss = { switcher.moving = null }, confirm = {}, cancel = { TextAction("Cancel", onClick = { switcher.moving = null }) }) {
            destinations.forEach { target ->
                Entry(
                    Icons.Outlined.GridView,
                    target.name,
                    onClick = {
                        browser.moveToSpace(tab, target)
                        browser.toast.show("Moved to ${target.name}")
                        switcher.moving = null
                    },
                    detail = tabCount(switcher.tabsIn(target).size),
                )
            }
        }
    }
    if (switcher.creating) {
        SpaceDialog(
            browser.spaces.profiles,
            onCreate = { name, profile ->
                browser.addSpace(name, profile)
                switcher.creating = false
                switcher.pick(Mode.Tabs)
            },
            onDismiss = { switcher.creating = false },
        )
    }
    if (switcher.clearing) ConfirmClearBrowsingData(browser, onDismiss = { switcher.clearing = false })
    if (switcher.closingAll) ConfirmCloseAll(switcher)
}
