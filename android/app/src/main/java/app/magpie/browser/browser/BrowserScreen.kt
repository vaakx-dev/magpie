package app.magpie.browser.browser

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.imeAnimationTarget
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.activity.compose.LocalActivity
import androidx.compose.ui.platform.LocalWindowInfo
import app.magpie.browser.address.BAR_HEIGHT
import app.magpie.browser.address.FLOATING_GAP
import app.magpie.browser.menu.Command
import app.magpie.browser.menu.Controller
import app.magpie.browser.menu.Customize
import app.magpie.browser.menu.Placement
import app.magpie.browser.address.AddressBar
import app.magpie.browser.address.Swipe
import app.magpie.browser.address.SwipeHint
import app.magpie.browser.address.Typing
import app.magpie.browser.context.ContextMenu
import app.magpie.browser.context.Peek
import app.magpie.browser.context.PeekSheet
import app.magpie.browser.download.DownloadBanner
import app.magpie.browser.download.DownloadsSheet
import app.magpie.browser.external.AppLinkPrompt
import app.magpie.browser.favorite.BookmarksSheet
import app.magpie.browser.favorite.EditHome
import app.magpie.browser.favorite.Home
import app.magpie.browser.space.ordinary
import app.magpie.browser.find.FindBar
import app.magpie.browser.history.HistorySheet
import app.magpie.browser.menu.MenuSheet
import app.magpie.browser.onboarding.Onboarding
import app.magpie.browser.password.LoginStrip
import app.magpie.browser.password.Opening
import app.magpie.browser.password.PasswordSheet
import app.magpie.browser.password.SavePrompt
import app.magpie.browser.permission.SitePrompt
import app.magpie.browser.permission.SystemPrompt
import app.magpie.browser.prompt.PromptView
import app.magpie.browser.reader.ReaderBar
import app.magpie.browser.reader.ReaderSheet
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MenuStyle
import app.magpie.browser.settings.SettingsScreen
import app.magpie.browser.site.HideBar
import app.magpie.browser.site.SiteSheet
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.LocalUiTokens
import app.magpie.browser.theme.ToastHost
import app.magpie.browser.update.UpdateBanner
import org.mozilla.geckoview.GeckoView

enum class Panel { Typing, Menu, Find, Site, Reader, History, Bookmarks, Downloads, Passwords, Settings, Customize, EditHome, Saved }

fun pageUncovered(
    onboardingDone: Boolean,
    tabBlank: Boolean,
    tabSwitcherOpen: Boolean,
    panel: Panel?,
): Boolean = onboardingDone && !tabBlank && !tabSwitcherOpen && (panel == null || panel == Panel.Find)

fun shouldOpenTyping(
    tabBlank: Boolean,
    adopted: Boolean,
    tabSwitcherOpen: Boolean,
): Boolean = tabBlank && !adopted && !tabSwitcherOpen

fun pageOverlayBottom(
    floating: Boolean,
    bottomChrome: Dp,
    navBottom: Dp,
    imeVisible: Boolean,
    lowerHeight: Dp,
): Dp = if (floating && !imeVisible && lowerHeight == 0.dp) maxOf(bottomChrome, navBottom) else bottomChrome

private val COVERS_PAGE = setOf(Panel.Typing, Panel.Settings)
private const val PROGRESS_DURATION_MS = 140
private const val PROGRESS_FADE_MS = 220
private val NOTICE_SPACING = 8.dp

@Composable
private fun Modifier.aboveNavigationBar(): Modifier = windowInsetsPadding(WindowInsets.navigationBars.only(WindowInsetsSides.Bottom))

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Modifier.aboveKeyboard() = windowInsetsPadding(WindowInsets.imeAnimationTarget)

@Composable
private fun Modifier.browserFrame(fullScreen: Boolean, floating: Boolean): Modifier = when {
    fullScreen -> background(MaterialTheme.colorScheme.background)
    floating -> background(LocalUiTokens.current.page).statusBarsPadding().clipToBounds()
    else -> background(LocalUiTokens.current.page).statusBarsPadding().aboveNavigationBar().clipToBounds()
}

@Composable
private fun Modifier.noticesInset(floating: Boolean, bottom: Dp, navBottom: Dp): Modifier = if (floating) {
    padding(bottom = maxOf(bottom, navBottom))
} else {
    aboveNavigationBar().padding(bottom = bottom)
}

@Composable
private fun HandleRequest(browser: Browser, hero: Hero, close: () -> Unit, open: (Panel) -> Unit) {
    LaunchedEffect(browser.request) {
        val request = browser.request ?: return@LaunchedEffect
        browser.consumeRequest()
        val tab = browser.tab
        if (tab?.id != request.id) return@LaunchedEffect
        hero.hide()
        close()
        if (request.typing && shouldOpenTyping(tab.blank, tab.adopted, hero.shown)) open(Panel.Typing)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun BrowserScreen(
    browser: Browser,
    onPageView: (GeckoView?) -> Unit = {},
    onPageVisible: (Boolean) -> Unit = {},
    onLeaveApp: () -> Unit = {},
) {
    if (!browser.settings.onboardingDone) {
        LaunchedEffect(Unit) { onPageVisible(false) }
        return Onboarding(browser)
    }
    val locked = browser.locked
    var requestedPanel by androidx.compose.runtime.saveable.rememberSaveable(locked) { mutableStateOf<Panel?>(null) }
    val panel = requestedPanel.takeUnless { locked }
    val utility = remember(locked, browser.tab?.id, browser.tab?.url) { mutableStateOf<Command?>(null) }
    var fromMenu by androidx.compose.runtime.saveable.rememberSaveable { mutableStateOf(false) }
    val open = { target: Panel ->
        if (!browser.locked) {
            fromMenu = requestedPanel == Panel.Menu && (target == Panel.Site || target == Panel.Customize)
            requestedPanel = target
        }
    }
    var findQuery by remember { mutableStateOf("") }
    var passwords by remember { mutableStateOf(Opening.Browse) }
    val close = {
        utility.value = null
        requestedPanel = null
        findQuery = ""
        passwords = Opening.Browse
    }
    val openPasswords = { opening: Opening ->
        passwords = opening
        open(Panel.Passwords)
    }
    val tab = browser.tab
    val scope = rememberCoroutineScope()
    val density = LocalDensity.current
    val hero = remember(browser, locked) { Hero(browser, scope, density) }
    HandleRequest(browser, hero, close, open)
    val controller = Controller(browser, LocalActivity.current, open, close, hero::open, utility)
    val width = with(density) { LocalWindowInfo.current.containerSize.width.toDp().value.toInt() }
    val swipe = remember(locked) { Swipe() }
    val pageVisible = pageUncovered(
        onboardingDone = true,
        tabBlank = tab?.blank != false || tab.failure != null,
        tabSwitcherOpen = hero.shown,
        panel = panel,
    )
    LaunchedEffect(pageVisible) { onPageVisible(pageVisible) }
    val fullScreen = tab?.fullScreen == true
    val edge = browser.settings.addressBar
    val toolbar = remember(scope) { ToolbarScroll(scope) }
    val imeVisible = WindowInsets.isImeVisible
    val barCoveredByIme = imeVisible && edge == Edge.Bottom && panel != Panel.Find
    val canHideToolbar = !locked && !fullScreen && !imeVisible && panel == null && !hero.shown &&
        tab?.blank == false && !tab.inReaderMode && !tab.selecting && tab.failure == null
    LaunchedEffect(canHideToolbar, tab?.id, edge) {
        if (!canHideToolbar) toolbar.reveal()
    }
    LaunchedEffect(tab?.id) { toolbar.reveal() }
    val floating = !locked && browser.settings.floatingBar && !fullScreen && panel != Panel.Find
    val navBottom = with(density) { WindowInsets.navigationBars.getBottom(density).toDp() }
    val visibleChrome = with(density) { toolbar.visiblePx.toDp() }
    val topChrome = if (edge == Edge.Top) visibleChrome else 0.dp
    val bottomChrome = if (edge == Edge.Bottom && !barCoveredByIme) visibleChrome else 0.dp
    val keyboard = if (fullScreen || panel in COVERS_PAGE) Modifier else Modifier.aboveKeyboard()
    val split = !locked && browser.settings.layout.placement == Placement.Split && !fullScreen && panel != Panel.Find
    val lowerHeight = if (split && !imeVisible) BAR_HEIGHT + (if (floating) FLOATING_GAP + navBottom else HAIRLINE) else 0.dp
    val bar = @Composable { lower: Boolean -> Chrome(controller, panel, passwords, swipe, hero, toolbar, width, lower, findQuery, close) }
    BrowserBack(browser, tab, onLeaveApp)
    BackHandler(enabled = fullScreen) { tab?.session?.exitFullScreen() }
    Box(Modifier.fillMaxSize().browserFrame(fullScreen, floating)) {
        Box(Modifier.fillMaxSize().then(keyboard).padding(bottom = lowerHeight).onGloballyPositioned { hero.page = it.bounds() }) {
            val pullable = panel == null && !hero.shown && !fullScreen && tab?.blank == false
            tab?.let {
                Page(
                    it,
                    pullable,
                    toolbar,
                    edge,
                    toolbarOverlaps = !fullScreen && !barCoveredByIme,
                    canHideToolbar,
                    onView = { created ->
                        browser.attachView(created)
                        onPageView(created)
                    },
                )
            }
            if (!fullScreen) {
                val overlayBottom = pageOverlayBottom(floating, bottomChrome, navBottom, imeVisible, lowerHeight)
                PageOverlay(browser, topChrome, overlayBottom, panel, openPasswords, open)
            }
        }
        val sheet = panel == Panel.Menu && (browser.settings.menuStyle == MenuStyle.Sheet || tab?.selecting == true)
        if (!fullScreen && !sheet) {
            Box(
                Modifier
                    .align(if (edge == Edge.Top) Alignment.TopCenter else Alignment.BottomCenter)
                    .graphicsLayer { translationY = toolbar.barTranslationY(edge) },
            ) {
                bar(false)
            }
            if (split) Box(Modifier.align(Alignment.BottomCenter)) { bar(true) }
        }
    }
    if (locked) return tab?.let { PagePrompts(browser, it) } ?: Unit
    if (hero.shown) {
        val switcherBottom = if (floating) (bottomChrome + lowerHeight - navBottom).coerceAtLeast(0.dp) else bottomChrome + lowerHeight
        val chrome = PaddingValues(top = topChrome, bottom = switcherBottom)
        TabSwitcher(browser, hero, chrome, notices = { Notices(browser, swipe, Modifier.matchParentSize()) }) {
            hero.hide()
            open(Panel.Settings)
        }
    }
    if (!fullScreen && !hero.shown) Notices(browser, swipe, Modifier.fillMaxSize().noticesInset(floating, bottomChrome + lowerHeight, navBottom))
    val returnToPage = { if (fromMenu) open(Panel.Menu) else close() }
    BrowserPanels(controller, panel, passwords, width, returnToPage) { findQuery = it; open(Panel.Find) }
    ToastHost()
}

@Composable
private fun BrowserBack(browser: Browser, tab: Tab?, onLeaveApp: () -> Unit) {
    if (browser.locked) {
        BackHandler { if (tab?.canGoBack == true) tab.session.goBack() }
        return
    }
    val action = tab?.let { backAction(it.canGoBack, it.origin) } ?: BackAction.PassThrough
    val exitOnRootBack = action == BackAction.PassThrough &&
        shouldExitOnRootBack(browser.hasPrivateTabs, browser.settings.privacy.clearOnExit)
    BackHandler(enabled = action != BackAction.PassThrough || exitOnRootBack) {
        if (exitOnRootBack) {
            browser.exit()
            onLeaveApp()
            return@BackHandler
        }
        val current = tab ?: return@BackHandler
        when (action) {
            BackAction.GoBack -> current.session.goBack()
            is BackAction.CloseToOpener -> browser.closeToOpener(current, action.openerTabId)
            BackAction.CloseAndLeaveApp -> {
                browser.closeQuietly(current)
                onLeaveApp()
            }
            BackAction.PassThrough -> Unit
        }
    }
    BackHandler(enabled = tab?.failure != null) { tab?.leaveError() }
    BackHandler(enabled = tab?.selecting == true) { tab?.selectItems(false) }
}

@Composable
private fun BrowserPanels(
    controller: Controller,
    panel: Panel?,
    passwords: Opening,
    width: Int,
    close: () -> Unit,
    onFind: (String) -> Unit,
) {
    val browser = controller.browser
    val tab = browser.tab
    if (browser.settings.menuStyle == MenuStyle.Sheet || (panel == Panel.Menu && tab?.selecting == true)) {
        MenuPanels(panel, controller, passwords, width, close)
    }
    when (panel) {
        Panel.Typing -> key(browser.space.id, tab?.id) { Typing(browser, onDismiss = close, onFind = onFind) }
        Panel.Site -> tab?.let { SiteSheet(browser, it, onDismiss = close) }
        Panel.Reader -> tab?.let { ReaderSheet(browser, it, onDismiss = close) }
        Panel.Settings -> SettingsPanel(browser, onBack = close)
        Panel.Customize -> Customize(controller, width, close)
        Panel.EditHome -> if (browser.space.ordinary) EditHome(browser.settings, close)
        Panel.Menu, Panel.Saved, Panel.History, Panel.Bookmarks, Panel.Downloads, Panel.Passwords, Panel.Find, null -> Unit
    }
    tab?.let { Asks(browser, it) }
}

@Composable
private fun BoxScope.PageOverlay(
    browser: Browser,
    top: Dp,
    bottom: Dp,
    panel: Panel?,
    openPasswords: (Opening) -> Unit,
    onOpen: (Panel) -> Unit,
) {
    val tab = browser.tab
    tab?.failure?.let { ErrorPage(tab, it); return }
    if (browser.locked) return
    if (tab?.blank != false) {
        val gap = if (browser.settings.layout.placement == Placement.Top) 16.dp else 24.dp
        Home(browser, Modifier.padding(top = top, bottom = bottom + gap), onOpen)
    }
    Progress(tab?.progress ?: PROGRESS_DONE, Modifier.align(Alignment.TopCenter).padding(top = top))
    if (panel != null || tab == null) return
    val strip = Modifier.align(Alignment.BottomCenter).padding(bottom = bottom)
    if (tab.selecting) HideBar(tab, strip) else LoginStrip(browser, tab, openPasswords, strip)
    if (tab.inReaderMode && !tab.blank) {
        ReaderBar(
            onStyle = { onOpen(Panel.Reader) },
            onExit = { tab.exitReader() },
            modifier = Modifier.align(Alignment.BottomCenter).padding(bottom = bottom + 12.dp),
        )
    }
}

@Composable
private fun Chrome(
    controller: Controller,
    panel: Panel?,
    passwords: Opening,
    swipe: Swipe,
    hero: Hero,
    toolbar: ToolbarScroll,
    width: Int,
    lower: Boolean,
    findQuery: String,
    close: () -> Unit,
) {
    val browser = controller.browser
    val edge = if (lower) Edge.Bottom else browser.settings.addressBar
    val tab = browser.tab
    val measured = if (lower) Modifier else Modifier.onSizeChanged { toolbar.maxHeightPx = it.height }
    val floating = browser.settings.floatingBar && !browser.locked && panel != Panel.Find
    val bottomInset = if (floating && edge == Edge.Bottom) Modifier.aboveNavigationBar() else Modifier
    Column(if (floating) measured.then(bottomInset) else measured.background(LocalUiTokens.current.page)) {
        if (!floating && edge == Edge.Bottom) HorizontalDivider(thickness = HAIRLINE, color = LocalUiTokens.current.hairline)
        if (browser.locked) {
            LockedBar(controller)
        } else if (panel == Panel.Find && tab != null) {
            Box(if (edge == Edge.Bottom) Modifier.windowInsetsPadding(WindowInsets.ime) else Modifier) {
                FindBar(tab, findQuery, onClose = close)
            }
        } else {
            Box(Modifier.graphicsLayer {
                if (browser.settings.switcherView == SwitcherView.Grid) {
                    alpha = hero.barAlpha
                    translationY = hero.barShift
                }
            }) {
                AddressBar(controller, swipe, hero, width, lower) {
                    if (browser.settings.menuStyle == MenuStyle.Popup) MenuPanels(panel, controller, passwords, width, close)
                }
            }
        }
        if (!floating && edge == Edge.Top) HorizontalDivider(thickness = HAIRLINE, color = LocalUiTokens.current.hairline)
    }
}

@Composable
private fun MenuPanels(
    panel: Panel?,
    controller: Controller,
    passwords: Opening,
    width: Int,
    onDismiss: () -> Unit,
) {
    val browser = controller.browser
    val settings = browser.settings
    when (panel) {
        Panel.Menu -> MenuSheet(controller, width, onDismiss)
        Panel.Saved -> BookmarksSheet(browser, onDismiss, savedOnly = true)
        Panel.History -> HistorySheet(browser, onDismiss = onDismiss)
        Panel.Bookmarks -> BookmarksSheet(browser, onDismiss = onDismiss)
        Panel.Downloads -> DownloadsSheet(browser.downloads, onDismiss = onDismiss, settings.menuStyle, settings.menuSide, settings.menuEdge)
        Panel.Passwords -> PasswordSheet(browser, passwords, onDismiss = onDismiss, style = settings.menuStyle)
        else -> Unit
    }
}

@Composable
private fun SettingsPanel(browser: Browser, onBack: () -> Unit) {
    var passwords by remember { mutableStateOf(false) }
    SettingsScreen(browser, onBack = onBack, onPasswords = { passwords = true })
    if (passwords) PasswordSheet(browser, Opening.Browse, onDismiss = { passwords = false }, style = MenuStyle.Sheet)
}

@Composable
private fun Notices(browser: Browser, swipe: Swipe, modifier: Modifier) {
    Column(
        modifier.padding(start = 12.dp, end = 12.dp, bottom = 10.dp),
        verticalArrangement = Arrangement.spacedBy(NOTICE_SPACING, Alignment.Bottom),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        SavePrompt(browser.autofill)
        UpdateBanner(browser.updates)
        DownloadBanner(browser.downloads)
        SwipeHint(browser, swipe, Modifier)
    }
}

@Composable
private fun PagePrompts(browser: Browser, tab: Tab) {
    tab.prompts.current?.let { PromptView(it, site = Uri.parse(tab.url).host ?: "This page", upload = { picked -> browser.uploads.copy(tab.id, picked) }) }
}

@Composable
private fun Asks(browser: Browser, tab: Tab) {
    PagePrompts(browser, tab)
    tab.permissions.site?.let { SitePrompt(it) }
    tab.permissions.system?.let { SystemPrompt(it) }
    var peek by remember(tab) { mutableStateOf<Peek?>(null) }
    tab.held?.let { element ->
        ContextMenu(browser, tab, element) { link ->
            tab.clearHeld()
            peek = Peek(tab.space, browser.clean(link))
        }
    }
    peek?.let { PeekSheet(browser, it) }
    tab.appLink?.let { pending ->
        AppLinkPrompt(appName = pending.app.label, onOpen = tab::openAppLink, onDismiss = tab::dismissAppLink)
    }
}

@Composable
private fun Page(
    tab: Tab,
    pullable: Boolean,
    toolbar: ToolbarScroll,
    edge: Edge,
    toolbarOverlaps: Boolean,
    canHideToolbar: Boolean,
    onView: (GeckoView?) -> Unit,
) {
    val backdrop = MaterialTheme.colorScheme.background.toArgb()
    val circle = MaterialTheme.colorScheme.surface.toArgb()
    val spinner = MaterialTheme.colorScheme.onSurface.toArgb()
    val haptics = LocalHapticFeedback.current
    val canHideState = rememberUpdatedState(canHideToolbar)
    AndroidView(
        factory = { context -> PageLayout(context, backdrop).also { onView(it.page) } },
        update = { layout ->
            layout.isEnabled = pullable
            layout.page.forwardSession = tab.session.takeIf { pullable && tab.canGoForward }
            layout.paint(backdrop, circle, spinner)
            layout.page.onScrollDelta = { delta -> toolbar.onDelta(delta, canHideState.value) }
            layout.page.onScrollEnd = { toolbar.onEnd(canHideState.value) }
            layout.translationY = if (toolbarOverlaps && edge == Edge.Top) toolbar.visiblePx else 0f
            layout.applyToolbar(
                maxHeightPx = if (toolbarOverlaps) toolbar.maxHeightPx else 0,
                clippingPx = if (toolbarOverlaps) toolbar.clippingPx() else 0,
            )
            layout.reloadOnPull {
                haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                tab.reload()
            }
            layout.observeLoad(tab.pageLoadId)
            if (tab.dormant) layout.hide() else layout.show(tab.session)
        },
        onRelease = {
            it.hide()
            onView(null)
        },
        modifier = Modifier.fillMaxSize(),
    )
}

@Composable
private fun Progress(progress: Int, modifier: Modifier = Modifier) {
    val loading = progress < PROGRESS_DONE
    val animatedProgress by animateFloatAsState(
        targetValue = (progress / PROGRESS_DONE.toFloat()).coerceIn(0f, 1f),
        animationSpec = tween(PROGRESS_DURATION_MS),
        label = "pageProgress",
    )
    val alpha by animateFloatAsState(
        targetValue = if (loading) 1f else 0f,
        animationSpec = tween(PROGRESS_FADE_MS),
        label = "pageProgressAlpha",
    )
    if (!loading && alpha <= 0.01f) return
    LinearProgressIndicator(
        progress = { animatedProgress },
        color = MaterialTheme.colorScheme.onSurface,
        trackColor = Color.Transparent,
        drawStopIndicator = {},
        gapSize = 0.dp,
        modifier = modifier.fillMaxWidth().height(2.dp).graphicsLayer { this.alpha = alpha },
    )
}
