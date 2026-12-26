package app.magpie.browser.browser

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.animate
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PageSize
import androidx.compose.foundation.pager.rememberPagerState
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
import androidx.compose.material.icons.outlined.Archive
import androidx.compose.material.icons.outlined.BookmarkBorder
import androidx.compose.material.icons.outlined.Language
import androidx.compose.material.icons.automirrored.outlined.ViewList
import androidx.compose.material.icons.automirrored.outlined.ViewSidebar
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
import androidx.compose.runtime.key
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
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
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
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
    compact: Boolean,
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
    var offset by remember { mutableFloatStateOf(0f) }
    var settling by remember { mutableStateOf(false) }
    val closePx = with(density) { CLOSE_DISTANCE.toPx() }
    val flingClosePx = with(density) { FLING_CLOSE_VELOCITY.toPx() }
    val fadePx = with(density) { FADE_DISTANCE.toPx() }
    val throwPx = with(density) { THROW_DISTANCE.toPx() }
    var crossedClose by remember { mutableStateOf(false) }
    val drag = rememberDraggableState { delta ->
        val next = offset + delta
        val reached = abs(next) >= closePx
        if (reached && !crossedClose) haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
        crossedClose = reached
        offset = next
    }
    val activeCard = active && selected == null
    val header = if (activeCard) colors.surfaceVariant else colors.surface
    val ink = colors.onSurface
    var cardMenu by remember { mutableStateOf(false) }
    DisposableEffect(tab) { onDispose { hero.forget(tab) } }
    Box(modifier) {
        Column(
            Modifier.height(if (compact) CLOSE_HIT_TARGET else CARD_HEIGHT)
                .graphicsLayer {
                    translationX = offset
                    alpha = 1f - (abs(offset) / fadePx).coerceAtMost(MAX_SWIPE_FADE)
                    settle(hero, active)
                }
                .draggable(
                    drag,
                    Orientation.Horizontal,
                    enabled = selected == null && !tab.pinned && !settling,
                    onDragStopped = { velocity ->
                        val flung = abs(velocity) >= flingClosePx &&
                            sign(velocity) == sign(offset) &&
                            abs(offset) >= closePx * FLING_DISTANCE_FRACTION
                        val close = abs(offset) >= closePx || flung
                        val target = if (close) sign(offset) * throwPx else 0f
                        settling = true
                        animate(offset, target) { value, _ -> offset = value }
                        settling = false
                        crossedClose = false
                        if (close) onClose()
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
            if (!compact) Preview(tab, Modifier.weight(1f).fillMaxWidth().padding(start = 4.dp, end = 4.dp, bottom = 4.dp).landing(tab, hero, active))
        }
        if (cardMenu) CardMenu(tab, canMoveToSpace, onPin, onMoveToSpace, onClose) { cardMenu = false }
    }
}

@Composable
private fun CardMenu(tab: Tab, canMoveToSpace: Boolean, onPin: () -> Unit, onMoveToSpace: () -> Unit, onClose: () -> Unit, dismiss: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    DropdownMenu(
        expanded = true,
        onDismissRequest = { dismiss() },
        shape = CARD_SHAPE,
        containerColor = colors.surface,
        tonalElevation = 0.dp,
    ) {
        DropdownMenuItem(
            text = { Text(if (tab.pinned) "Unpin tab" else "Pin tab") },
            leadingIcon = { Icon(Icons.Outlined.PushPin, contentDescription = null) },
            onClick = {
                dismiss()
                onPin()
            },
        )
        if (canMoveToSpace) {
            DropdownMenuItem(
                text = { Text("Move to space…") },
                leadingIcon = { Icon(Icons.AutoMirrored.Outlined.DriveFileMove, contentDescription = null) },
                onClick = {
                    dismiss()
                    onMoveToSpace()
                },
            )
        }
        DropdownMenuItem(
            text = { Text("Close tab") },
            leadingIcon = { Icon(Icons.Outlined.Close, contentDescription = null) },
            onClick = {
                dismiss()
                onClose()
            },
        )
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
        Modifier.sizeIn(minWidth = 36.dp, minHeight = 34.dp)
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
        Segment(mode == Mode.Archive, "Archive", { onPick(Mode.Archive) }) { Icon(Icons.Outlined.Archive, "Archive", Modifier.size(20.dp)) }
        Segment(mode == Mode.Saved, "Saved", { onPick(Mode.Saved) }) { Icon(Icons.Outlined.BookmarkBorder, "Saved", Modifier.size(20.dp)) }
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
private fun SpaceStrip(switcher: Switcher) {
    val spaces = switcher.spaces
    val activePage = spaces.indexOf(switcher.space).coerceAtLeast(0)
    val pager = rememberPagerState(initialPage = activePage) { spaces.size }
    val scope = rememberCoroutineScope()
    LaunchedEffect(switcher.space, spaces) {
        if (pager.currentPage != activePage) pager.scrollToPage(activePage)
        snapshotFlow { pager.settledPage }.collect { page ->
            val target = spaces.getOrNull(page) ?: return@collect
            if (target != switcher.space) {
                switcher.state.pick(Mode.Tabs)
                switcher.browser.switch(target)
            }
        }
    }
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val width = minOf(144.dp, maxWidth / 2)
        HorizontalPager(
            state = pager,
            pageSize = PageSize.Fixed(width),
            contentPadding = PaddingValues(horizontal = (maxWidth - width) / 2),
            key = { spaces[it].id },
            modifier = Modifier.height(46.dp),
        ) { index ->
            val colors = MaterialTheme.colorScheme
            val active = pager.currentPage == index
            Box(
                Modifier.fillMaxWidth().padding(horizontal = 3.dp).clip(CONTROL_SHAPE)
                    .background(if (active) colors.surfaceVariant else Color.Transparent)
                    .clickable { scope.launch { pager.animateScrollToPage(index) } }.padding(8.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(spaces[index].name, maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 14.sp,
                    color = if (active) colors.onSurface else colors.onSurfaceVariant)
            }
        }
    }
}

@Composable
private fun SwitcherHeader(switcher: Switcher) {
    if (switcher.mode == Mode.Tabs) SpaceStrip(switcher)
    else Text(switcher.mode.name, Modifier.padding(horizontal = 16.dp, vertical = 12.dp), style = MaterialTheme.typography.titleSmall)
    HorizontalDivider(thickness = HAIRLINE, color = LocalUiTokens.current.hairline)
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
        SwitcherView.entries.forEach { view ->
            val icon = when (view) {
                SwitcherView.Grid -> Icons.Outlined.GridView
                SwitcherView.Compact -> Icons.AutoMirrored.Outlined.ViewList
                SwitcherView.Sidebar -> Icons.AutoMirrored.Outlined.ViewSidebar
            }
            Item(icon, view.label, onClick = { choose { browser.settings.switcherView = view } }) {
                if (switcher.view == view) Icon(Icons.Outlined.Check, "Selected")
            }
        }
        if (switcher.mode.showsTabs) {
            Item(Icons.Outlined.Language, "Group by site", onClick = { choose { switcher.state.grouped = !switcher.state.grouped } }) {
                if (switcher.state.grouped) Icon(Icons.Outlined.Check, "Selected")
            }
            Item(Icons.Outlined.Close, "Close all tabs", onClick = { choose { switcher.closingAll = true } }.takeIf { switcher.tabs.isNotEmpty() })
            Item(Icons.Outlined.CheckCircleOutline, "Select tabs", onClick = { choose { switcher.state.selection = emptySet() } })
        }
        Divider()
        Item(Icons.Outlined.DeleteSweep, "Delete browsing data", onClick = { choose { switcher.clearing = true } })
        Item(Icons.Outlined.Settings, "Settings", onClick = { choose(onSettings) })
    }
}

@Composable
private fun Toolbar(switcher: Switcher, onSettings: () -> Unit, onDismiss: () -> Unit) {
    val left = switcher.browser.settings.menuSide == MenuSide.Left
    Row(Modifier.fillMaxWidth().height(54.dp).padding(horizontal = 6.dp),
        horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
        val segments = @Composable { Segments(switcher.mode, switcher.tabsIn(switcher.space).size, switcher::pick) }
        val more = @Composable {
            Box {
                IconButton(onClick = { switcher.menu = true }, shape = CONTROL_SHAPE) {
                    Icon(Icons.Outlined.MoreVert, "More", tint = MaterialTheme.colorScheme.onSurface)
                }
                if (switcher.menu) SwitcherMenu(switcher, onSettings, onDismiss)
            }
        }
        if (left) more() else segments()
        Plus {
            switcher.open()
            onDismiss()
        }
        if (left) segments() else more()
    }
}

@Composable
private fun LibraryRow(title: String, url: String, onOpen: () -> Unit) {
    Column(Modifier.fillMaxWidth().clip(CONTROL_SHAPE).background(MaterialTheme.colorScheme.surface).clickable(onClick = onOpen).padding(12.dp)) {
        Text(title.ifBlank { url }, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodyMedium)
        if (title.isNotBlank()) Text(url, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
private fun BandHeader(band: Band<Tab>, switcher: Switcher) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(band.label, Modifier.weight(1f), style = MaterialTheme.typography.labelLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
        if (band.site && switcher.state.selection == null) {
            TextAction("Close ${band.closable.size} unpinned", onClick = { switcher.browser.close(band.closable) })
        }
    }
}

@Composable
private fun Grid(switcher: Switcher, hero: Hero, modifier: Modifier) {
    val browser = switcher.browser
    val state = switcher.state
    val query = state.query.trim()
    val compact = switcher.view != SwitcherView.Grid
    val columns = if (compact || !switcher.mode.showsTabs && switcher.mode != Mode.Spaces) 1 else 2
    val bands = state.bands(switcher.tabs)
    val grid = key(query, state.grouped) {
        val index = remember {
            val active = browser.tab
            val before = bands.takeWhile { active !in it.tabs }
            val current = bands.getOrNull(before.size)
            if (current == null || query.isNotEmpty()) 0 else before.sumOf { 1 + it.tabs.size } + current.tabs.indexOf(active) + 1
        }
        rememberLazyGridState(initialFirstVisibleItemIndex = index)
    }
    LazyVerticalGrid(
        GridCells.Fixed(columns), modifier, grid,
        contentPadding = PaddingValues(12.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalArrangement = Arrangement.spacedBy(if (compact) 6.dp else 10.dp),
    ) {
        when (switcher.mode) {
            Mode.Archive -> {
                val entries = browser.archive.items.asReversed().filter { matches(query, it.tab.title, it.tab.url) }
                if (entries.isEmpty()) item { Note(if (query.isEmpty()) "No archived tabs" else "No matching tabs") }
                items(entries) { entry ->
                    LibraryRow(entry.tab.title, entry.tab.url) {
                        browser.restoreArchived(entry)
                        hero.hide()
                    }
                }
            }
            Mode.Saved -> {
                val entries = browser.favorites.list.filter { matches(query, it.title, it.url) || it.folder.contains(query, true) }
                if (entries.isEmpty()) item { Note(if (query.isEmpty()) "No saved pages" else "No matching pages") }
                items(entries) { entry ->
                    LibraryRow(entry.title, entry.url) {
                        browser.open(switcher.space).load(entry.url)
                        hero.hide()
                    }
                }
            }
            Mode.Spaces -> {
                items(switcher.spaces.filter { it.name.contains(query, true) }, key = Space::id) { space ->
                    SpaceCard(space, switcher.tabsIn(space), space == switcher.space, Modifier.animateItem()) {
                        browser.switch(space)
                        switcher.pick(Mode.Tabs)
                    }
                }
                item { NewSpaceCard { switcher.creating = true } }
            }
            Mode.Tabs, Mode.Private -> {
                if (bands.isEmpty()) item(span = { GridItemSpan(maxLineSpan) }) { Note(empty(switcher, query)) }
                bands.forEach { band ->
                    item(span = { GridItemSpan(maxLineSpan) }) { BandHeader(band, switcher) }
                    items(band.tabs, key = Tab::id) { tab ->
                        val selected = state.selection?.let { tab.id in it }
                        TabCard(
                            tab, hero, active = tab == browser.tab, compact = compact, selected = selected,
                            canMoveToSpace = tab.space != Space.PRIVATE && switcher.spaces.size > 1,
                            modifier = Modifier.animateItem(),
                            onTap = { if (selected != null) state.mark(tab.id) else hero.enter(tab) },
                            onPin = { browser.togglePin(tab) },
                            onMoveToSpace = { switcher.moving = tab },
                            onClose = { browser.close(tab) },
                        )
                    }
                }
            }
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
private fun SwitcherPanel(switcher: Switcher, hero: Hero, chrome: Dp, content: @Composable (Modifier) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val view = switcher.view
    val grid = view == SwitcherView.Grid
    val compact = view == SwitcherView.Compact
    val settings = switcher.browser.settings
    val right = settings.menuSide == MenuSide.Right
    val alignment = when {
        compact -> Alignment.BottomCenter
        right -> Alignment.CenterEnd
        else -> Alignment.CenterStart
    }
    val backdrop = when {
        grid -> Modifier.drawBehind { backdrop(colors.background, hero) }
        switcher.browser.space == Space.PRIVATE && switcher.mode != Mode.Private -> Modifier.background(colors.background)
        else -> Modifier.background(colors.scrim.copy(alpha = 0.32f * hero.progress))
    }
    val top = if (compact && settings.addressBar == Edge.Top) chrome else 0.dp
    val bottom = if (compact && settings.addressBar == Edge.Bottom) chrome else 0.dp
    Box(Modifier.fillMaxSize().then(backdrop)) {
        if (!grid) {
            Box(Modifier.matchParentSize().clickable(remember { MutableInteractionSource() }, indication = null) { hero.zoomTo(Side.Page) })
        }
        Box(Modifier.fillMaxSize().systemBarsPadding().imePadding().padding(top = top, bottom = bottom), contentAlignment = alignment) {
            val panel = when (view) {
                SwitcherView.Grid -> Modifier.fillMaxSize()
                SwitcherView.Compact -> Modifier.fillMaxWidth().graphicsLayer { translationY = size.height * (1f - hero.progress) }
                    .clip(RoundedCornerShape(topStart = 18.dp, topEnd = 18.dp)).background(colors.background)
                SwitcherView.Sidebar -> Modifier.widthIn(max = 390.dp).fillMaxHeight().graphicsLayer {
                    translationX = size.width * (1f - hero.progress) * if (right) 1f else -1f
                }.background(colors.background)
            }
            content(panel.pointerInput(Unit) { detectTapGestures(onTap = {}) })
        }
        if (grid && switcher.mode.showsTabs && (switcher.mode == Mode.Private) == (switcher.browser.space == Space.PRIVATE)) {
            switcher.browser.tab?.let { Ghost(it, hero) }
        }
    }
}

@Composable
fun TabSwitcher(browser: Browser, hero: Hero, chrome: Dp, notices: @Composable BoxScope.() -> Unit, onSettings: () -> Unit) {
    val switcher = remember(browser) { Switcher(browser) }
    val state = switcher.state
    if (switcher.mode == Mode.Private) Secret()
    BackHandler { if (state.selection != null) state.selection = null else hero.zoomTo(Side.Page) }
    SwitcherPanel(switcher, hero, chrome) { panel ->
        Column(panel) {
            when (val chosen = state.selection) {
                null -> SwitcherHeader(switcher)
                else -> SelectBar(chosen.size, onDone = { state.selection = null }, onClose = switcher::closeSelected)
            }
            val fill = switcher.view != SwitcherView.Compact
            Box(Modifier.weight(1f, fill = fill)) {
                key(switcher.mode, switcher.space.id) { Grid(switcher, hero, if (fill) Modifier.fillMaxSize() else Modifier.fillMaxWidth()) }
                notices()
            }
            Column(Modifier.graphicsLayer { alpha = hero.dockAlpha; translationY = hero.dockShift }) {
                Toolbar(switcher, onSettings, onDismiss = hero::hide)
                SearchBox(state.query, switcher.mode.search, { state.query = it }, Modifier.padding(start = 12.dp, end = 12.dp, bottom = 12.dp, top = 2.dp))
            }
        }
    }
    switcher.moving?.let { tab ->
        val destinations = switcher.spaces.filter { it != tab.space }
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
