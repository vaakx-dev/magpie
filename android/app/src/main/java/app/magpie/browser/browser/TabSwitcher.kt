package app.magpie.browser.browser

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitHorizontalTouchSlopOrCancellation
import androidx.compose.foundation.gestures.horizontalDrag
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.ui.geometry.Offset
import app.magpie.browser.theme.host
import androidx.compose.foundation.gestures.detectTapGestures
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
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.DriveFileMove
import androidx.compose.material.icons.outlined.Archive
import androidx.compose.material.icons.outlined.AddToPhotos
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.GridView
import androidx.compose.material.icons.outlined.PushPin
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import androidx.compose.ui.unit.sp
import app.magpie.browser.favicon.Favicon
import app.magpie.browser.privacy.Secret
import app.magpie.browser.settings.ConfirmClearBrowsingData
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.space.Space
import app.magpie.browser.space.SpaceDialog
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Confirmation
import app.magpie.browser.theme.Dialog
import app.magpie.browser.theme.Entry
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.LocalUiTokens
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.SearchBox
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.tabCount
import kotlinx.coroutines.launch
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlin.math.sign

private const val MAX_SWIPE_FADE = 0.7f
private const val SPACE_MARKS = 5
private const val SETTLE_SCALE = 1.02f
private const val MUTED_ALPHA = 0.6f
internal val SWITCHER_SHAPE = RoundedCornerShape(12.dp)
private val PREVIEW_CORNER = 8.dp
private val CARD_HEIGHT = 238.dp
private val SPACE_CARD_HEIGHT = 128.dp
private val CLOSE_DISTANCE = 90.dp
private val FLING_CLOSE_VELOCITY = 600.dp
private val FADE_DISTANCE = 300.dp
private val THROW_DISTANCE = 400.dp
private val ACTIVE_CARD_BORDER = 1.5.dp
private val CLOSE_HIT_TARGET = 48.dp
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
                if (!tab.blank) Favicon(tab.url, 40.dp, tab.retention)
                val host = if (tab.blank) "New tab" else host(tab.url)
                if (host.isNotEmpty()) {
                    Text(
                        host,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        fontSize = 12.sp,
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
    .clip(RoundedCornerShape(PREVIEW_CORNER))

private fun GraphicsLayerScope.settle(hero: Hero, active: Boolean) {
    alpha *= hero.progress
    if (active) return
    scaleX = lerp(SETTLE_SCALE, 1f, hero.progress)
    scaleY = scaleX
}

internal fun shouldDismiss(distance: Float, velocity: Float): Boolean = abs(distance) >= CLOSE_DISTANCE.value ||
    abs(velocity) >= FLING_CLOSE_VELOCITY.value && sign(velocity) == sign(distance) && abs(distance) >= CLOSE_DISTANCE.value * FLING_DISTANCE_FRACTION

@Composable
private fun Modifier.swipeClose(compact: Boolean, onClose: () -> Unit): Modifier {
    val haptics = LocalHapticFeedback.current
    val scope = rememberCoroutineScope()
    val close by rememberUpdatedState(onClose)
    var offset by remember { mutableFloatStateOf(0f) }
    var settling by remember { mutableStateOf(false) }
    return graphicsLayer {
        translationX = offset
        alpha = 1f - (abs(offset) / FADE_DISTANCE.toPx()).coerceAtMost(MAX_SWIPE_FADE)
    }.pointerInput(compact) {
        val threshold = CLOSE_DISTANCE.toPx()
        val hit = CLOSE_HIT_TARGET.toPx()
        awaitEachGesture {
            val down = awaitFirstDown(requireUnconsumed = false)
            if (settling || down.position.x >= size.width - hit && (compact || down.position.y <= hit)) return@awaitEachGesture
            val velocity = VelocityTracker()
            velocity.addPosition(down.uptimeMillis, down.position)
            val drag = awaitHorizontalTouchSlopOrCancellation(down.id) { change, excess ->
                change.consume()
                offset = excess
            } ?: return@awaitEachGesture
            velocity.addPosition(drag.uptimeMillis, drag.position)
            val released = horizontalDrag(drag.id) { change ->
                val next = offset + change.positionChange().x
                if (abs(offset) < threshold && abs(next) >= threshold) haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                offset = next
                velocity.addPosition(change.uptimeMillis, change.position)
                change.consume()
            }
            val dismiss = released && shouldDismiss(offset / density, velocity.calculateVelocity().x / density)
            val target = if (dismiss) sign(offset) * maxOf(THROW_DISTANCE.toPx(), size.width.toFloat()) else 0f
            settling = true
            scope.launch {
                animate(offset, target) { value, _ -> offset = value }
                settling = false
                if (dismiss) close()
            }
        }
    }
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
    val haptics = LocalHapticFeedback.current
    val swipe = if (selected == null && !tab.pinned) Modifier.swipeClose(compact, onClose) else Modifier
    val activeCard = active && selected == null
    val header = when {
        activeCard && !compact -> colors.onSurface
        activeCard -> colors.surfaceVariant
        else -> colors.surface
    }
    val ink = if (activeCard && !compact) colors.surface else colors.onSurface
    var cardMenu by remember { mutableStateOf(false) }
    DisposableEffect(tab) { onDispose { hero.forget(tab) } }
    Box(modifier) {
        Column(
            Modifier.height(if (compact) 56.dp else CARD_HEIGHT)
                .graphicsLayer { settle(hero, active) }
                .then(swipe)
                .clip(SWITCHER_SHAPE)
                .background(colors.surface)
                .border(if (activeCard) ACTIVE_CARD_BORDER else HAIRLINE, if (activeCard) colors.onSurface else colors.outlineVariant, SWITCHER_SHAPE)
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
                Modifier.height(if (compact) 56.dp else CLOSE_HIT_TARGET).fillMaxWidth().background(header).padding(start = 10.dp),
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
                Column(Modifier.weight(1f).padding(start = if (compact) 10.dp else 8.dp, end = 2.dp)) {
                    Text(tab.label, color = ink, fontSize = if (compact) 14.sp else 12.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    if (compact && !tab.blank) Text(host(tab.url), color = colors.onSurfaceVariant, fontSize = 12.sp,
                        maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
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
            modifier = Modifier.height(48.dp),
        ) { index ->
            val colors = MaterialTheme.colorScheme
            val active = pager.currentPage == index
            Box(
                Modifier.fillMaxWidth().padding(horizontal = 3.dp).clip(CONTROL_SHAPE)
                    .background(if (active) colors.surfaceVariant else Color.Transparent)
                    .clickable { if (active) switcher.pick(Mode.Spaces) else scope.launch { pager.animateScrollToPage(index) } }.padding(8.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(spaces[index].name, maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 14.sp,
                    color = if (active) colors.onSurface else colors.onSurfaceVariant)
            }
        }
    }
}

@Composable
private fun SwitcherHeader(switcher: Switcher, hero: Hero, onSettings: () -> Unit) {
    val sidebar = switcher.view == SwitcherView.Sidebar
    val state = switcher.state
    if (!sidebar && state.mode == Mode.Tabs) return SpaceStrip(switcher)
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        Row(Modifier.fillMaxWidth().height(48.dp).padding(start = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                when {
                    state.detail != null -> TextAction("Back", onClick = { state.detail = null })
                    sidebar && this@BoxWithConstraints.maxWidth < 248.dp && state.mode != Mode.Private -> SpaceButton(switcher, true, Modifier.size(48.dp))
                    else -> Text(state.mode.label, style = MaterialTheme.typography.titleSmall, maxLines = 1)
                }
            }
            if (state.mode == Mode.Saved) {
                TextAction("All", onClick = { state.later = false }, enabled = state.later)
                TextAction("Play Later", onClick = { state.later = true }, enabled = !state.later)
            }
            if (sidebar) More(switcher, hero, onSettings)
        }
    }
}

@Composable
private fun SelectBar(count: Int, onDone: () -> Unit, onClose: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Row(Modifier.fillMaxWidth().height(52.dp).padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        TextAction("Done", onClick = onDone)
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
private fun BandHeader(band: Band<Tab>, switcher: Switcher) {
    Row(Modifier.fillMaxWidth().height(32.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(band.label, Modifier.weight(1f), style = MaterialTheme.typography.labelLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
        if (band.site && switcher.state.selection == null) {
            TextAction("Close ${band.closable.size} unpinned", onClick = { switcher.browser.close(band.closable) })
        }
    }
}

internal fun switcherRows(view: SwitcherView, mode: Mode): Arrangement.Vertical {
    val gap = when {
        !mode.showsTabs -> 8.dp
        view == SwitcherView.Grid -> 10.dp
        else -> 4.dp
    }
    return Arrangement.spacedBy(gap, Alignment.Bottom)
}

@Composable
private fun Grid(switcher: Switcher, hero: Hero, modifier: Modifier, positions: MutableMap<Pair<Mode, String>, LazyGridState>) {
    val browser = switcher.browser
    val state = switcher.state
    val query = state.query.trim()
    val compact = switcher.view != SwitcherView.Grid
    val bands = switcher.bands
    val headers = bands.any { it.label != "Today" }
    val scope = switcher.mode to switcher.space.id
    val grid = remember(query, state.grouped, state.detail, state.later) {
        val active = browser.tab
        val before = bands.takeWhile { active !in it.tabs }
        val current = bands.getOrNull(before.size)
        val index = if (current == null || query.isNotEmpty()) 0 else before.sumOf { it.tabs.size } +
            current.tabs.indexOf(active) + if (headers) before.size + 1 else 0
        if (query.isNotEmpty() || state.detail != null || state.later || state.grouped) LazyGridState(index)
        else positions.getOrPut(scope) { LazyGridState(index) }
    }
    BoxWithConstraints(modifier) {
        val columns = switcherColumns(switcher.view, switcher.mode, maxWidth.value.toInt())
        LazyVerticalGrid(
            GridCells.Fixed(columns), if (switcher.view == SwitcherView.Compact) Modifier.fillMaxWidth() else Modifier.fillMaxSize(), grid,
            contentPadding = PaddingValues(horizontal = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalArrangement = switcherRows(switcher.view, switcher.mode),
        ) {
            when (switcher.mode) {
                Mode.Saved, Mode.Archive, Mode.RecentlyClosed -> library(switcher, hero)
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
                        if (headers) item(span = { GridItemSpan(maxLineSpan) }) { BandHeader(band, switcher) }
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
}

private fun empty(switcher: Switcher, query: String): String = when {
    query.isNotEmpty() -> "No matching tabs"
    switcher.mode == Mode.Private -> "No private tabs. Private tabs close when you leave."
    else -> "No tabs in ${switcher.space.name}. Tap + to open one."
}

@Composable
private fun ConfirmClose(switcher: Switcher, tabs: List<Tab>) {
    val place = if (switcher.mode == Mode.Private) "Private" else switcher.space.name
    Confirmation(
        "Close ${tabCount(tabs.size)}?",
        "Closes ${tabCount(tabs.size)} in $place" + (if (tabs.any { it.pinned }) ", including pinned tabs." else ".") +
            if (switcher.mode == Mode.Private) " This cannot be undone." else "",
        "Close",
        onConfirm = {
            switcher.browser.close(tabs)
            switcher.pendingClose = null
        },
        onDismiss = { switcher.pendingClose = null },
    )
}

@Composable
private fun SwitcherPanel(switcher: Switcher, hero: Hero, chrome: PaddingValues, content: @Composable (Modifier) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val view = switcher.view
    val grid = view == SwitcherView.Grid
    val compact = view == SwitcherView.Compact
    val settings = switcher.browser.settings
    val right = settings.menuSide == MenuSide.Right
    val alignment = when {
        grid -> Alignment.Center
        compact -> Alignment.BottomCenter
        right -> Alignment.CenterEnd
        else -> Alignment.CenterStart
    }
    val slide = remember(view) { Animatable(if (view == SwitcherView.Sidebar && !hero.flying) 0f else 1f) }
    LaunchedEffect(slide) { if (slide.value < 1f) slide.animateTo(1f, tween(ZOOM_MS)) }
    val backdrop = when {
        (switcher.browser.space == Space.PRIVATE) != (switcher.mode == Mode.Private) -> Modifier.background(colors.background)
        grid -> Modifier.drawBehind { backdrop(colors.background, hero) }
        else -> Modifier.background(Color.Black.copy(alpha = 0.18f * hero.progress))
    }
    Box(Modifier.fillMaxSize().then(backdrop)) {
        if (!grid) {
            Box(Modifier.matchParentSize().clickable(remember { MutableInteractionSource() }, indication = null) { hero.zoomTo(Side.Page) })
        }
        BoxWithConstraints(Modifier.fillMaxSize().systemBarsPadding().imePadding().padding(if (compact) chrome else PaddingValues(0.dp)), contentAlignment = alignment) {
            val panel = when (view) {
                SwitcherView.Grid -> Modifier.widthIn(max = 600.dp).fillMaxSize()
                SwitcherView.Compact -> Modifier.fillMaxWidth().heightIn(max = maxHeight * 0.75f).graphicsLayer { translationY = size.height * (1f - hero.progress) }
                    .clip(RoundedCornerShape(topStart = 16.dp, topEnd = 16.dp)).background(colors.background)
                SwitcherView.Sidebar -> Modifier.width(sidebarWidth(maxWidth.value.toInt()).dp).fillMaxHeight().graphicsLayer {
                    translationX = size.width * (1f - hero.progress * slide.value) * if (right) 1f else -1f
                }.background(colors.background).drawBehind {
                    val x = if (right) 0f else size.width
                    drawLine(colors.outlineVariant, Offset(x, 0f), Offset(x, size.height), 2.dp.toPx())
                }
            }
            content(panel.pointerInput(Unit) { detectTapGestures(onTap = {}) })
        }
        if (grid && switcher.mode.showsTabs && (switcher.mode == Mode.Private) == (switcher.browser.space == Space.PRIVATE)) {
            switcher.browser.tab?.let { Ghost(it, hero) }
        }
    }
}

@Composable
fun TabSwitcher(browser: Browser, hero: Hero, chrome: PaddingValues, notices: @Composable BoxScope.() -> Unit, onSettings: () -> Unit) {
    val switcher = remember(browser) { Switcher(browser) }
    val state = switcher.state
    if (switcher.mode == Mode.Private) Secret()
    val positions = remember { mutableMapOf<Pair<Mode, String>, LazyGridState>() }
    BackHandler {
        when {
            state.detail != null -> state.detail = null
            state.selection != null -> state.selection = null
            state.query.isNotEmpty() -> state.query = ""
            !state.mode.showsTabs -> switcher.pick(Mode.Tabs)
            else -> hero.zoomTo(Side.Page)
        }
    }
    SwitcherPanel(switcher, hero, chrome) { panel ->
        Column(panel) {
            when (val chosen = state.selection) {
                null -> SwitcherHeader(switcher, hero, onSettings)
                else -> SelectBar(chosen.size, onDone = { state.selection = null }, onClose = switcher::closeSelected)
            }
            val fill = switcher.view != SwitcherView.Compact
            key(switcher.mode, switcher.space.id) {
                if (state.detail == null && state.selection == null) {
                    SearchBox(state.query, switcher.mode.search, { state.query = it }, Modifier.padding(horizontal = 12.dp, vertical = 2.dp))
                }
                Box(Modifier.weight(1f, fill = fill).padding(top = 8.dp, bottom = 12.dp)) {
                    Grid(switcher, hero, if (fill) Modifier.fillMaxSize() else Modifier.fillMaxWidth(), positions)
                    if (state.mode != Mode.Private) notices()
                }
                Box(Modifier.graphicsLayer { alpha = hero.dockAlpha; translationY = hero.dockShift }) {
                    if (switcher.view == SwitcherView.Sidebar) SidebarBar(switcher, hero) else Dock(switcher, hero, onSettings)
                }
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
    switcher.pendingClose?.let { ConfirmClose(switcher, it) }
}
