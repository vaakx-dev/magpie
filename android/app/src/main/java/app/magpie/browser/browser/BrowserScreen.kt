package app.magpie.browser.browser

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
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
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import app.magpie.browser.R
import app.magpie.browser.address.Actions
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

enum class Panel { Typing, Menu, Find, Site, Reader, History, Bookmarks, Downloads, Passwords, Settings }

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

private val COVERS_PAGE = setOf(Panel.Typing, Panel.Settings)
private const val WELCOME_ALPHA = 0.35f
private const val PROGRESS_DURATION_MS = 140
private const val PROGRESS_FADE_MS = 220
private val NOTICE_SPACING = 8.dp

@Composable
private fun Modifier.aboveNavigationBar(): Modifier = windowInsetsPadding(WindowInsets.navigationBars.only(WindowInsetsSides.Bottom))

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Modifier.aboveKeyboard() = windowInsetsPadding(WindowInsets.imeAnimationTarget)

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
    var panel by remember { mutableStateOf<Panel?>(null) }
    var passwords by remember { mutableStateOf(Opening.Browse) }
    val close = {
        panel = null
        passwords = Opening.Browse
    }
    val openPasswords = { opening: Opening ->
        passwords = opening
        panel = Panel.Passwords
    }
    val tab = browser.tab
    val scope = rememberCoroutineScope()
    val density = LocalDensity.current
    val hero = remember(browser) { Hero(browser, scope, density) }
    LaunchedEffect(tab?.id) {
        if (tab != null && shouldOpenTyping(tab.blank, tab.adopted, hero.shown)) panel = Panel.Typing
    }
    LaunchedEffect(browser.linked) {
        if (browser.linked == null) return@LaunchedEffect
        panel = null
        hero.hide()
    }
    val swipe = remember { Swipe() }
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
    val canHideToolbar = !fullScreen && !imeVisible && panel == null && !hero.shown &&
        tab?.blank == false && !tab.inReaderMode && !tab.selecting && tab.failure == null
    LaunchedEffect(canHideToolbar, tab?.id, edge) {
        if (!canHideToolbar) toolbar.reveal()
    }
    LaunchedEffect(tab?.id) {
        toolbar.reveal()
    }
    val visibleChrome = with(density) { toolbar.visiblePx.toDp() }
    val bottomChrome = if (edge == Edge.Bottom && !barCoveredByIme) visibleChrome else 0.dp
    val frame = if (fullScreen) {
        Modifier.background(MaterialTheme.colorScheme.background)
    } else {
        Modifier.background(LocalUiTokens.current.page).statusBarsPadding().aboveNavigationBar().clipToBounds()
    }
    val keyboard = if (fullScreen || panel in COVERS_PAGE) Modifier else Modifier.aboveKeyboard()
    BrowserBack(browser, tab, onLeaveApp)
    BackHandler(enabled = fullScreen) { tab?.session?.exitFullScreen() }
    Box(Modifier.fillMaxSize().then(frame)) {
        Box(Modifier.fillMaxSize().then(keyboard).onGloballyPositioned { hero.page = it.bounds() }) {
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
            if (!fullScreen) PageStatus(tab, edge, toolbar)
            if (!fullScreen && panel == null) {
                tab?.let { current ->
                    val bottom = Modifier.align(Alignment.BottomCenter).padding(bottom = bottomChrome)
                    if (current.selecting) HideBar(current, bottom)
                    else if (current.failure == null) LoginStrip(browser, current, openPasswords, bottom)
                    if (current.inReaderMode && !current.blank) {
                        ReaderBar(
                            onStyle = { panel = Panel.Reader },
                            onExit = { current.exitReader() },
                            modifier = Modifier
                                .align(Alignment.BottomCenter)
                                .padding(bottom = bottomChrome + 12.dp),
                        )
                    }
                }
            }
        }
        if (!fullScreen) {
            Box(
                Modifier
                    .align(if (edge == Edge.Top) Alignment.TopCenter else Alignment.BottomCenter)
                    .graphicsLayer { translationY = toolbar.barTranslationY(edge) },
            ) {
                BrowserBar(browser, toolbar, swipe, hero, panel, passwords, { panel = it }, close)
            }
        }
    }
    if (hero.shown) {
        TabSwitcher(browser, hero, notices = { Notices(browser, swipe, Modifier.matchParentSize()) }) {
            hero.hide()
            panel = Panel.Settings
        }
    }
    if (!fullScreen && !hero.shown) Notices(browser, swipe, Modifier.fillMaxSize().aboveNavigationBar().padding(bottom = bottomChrome))
    BrowserPanels(browser, panel, passwords, { panel = it }, close)
    ToastHost()
}

@Composable
private fun BrowserBack(browser: Browser, tab: Tab?, onLeaveApp: () -> Unit) {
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
private fun BoxScope.PageStatus(tab: Tab?, edge: Edge, toolbar: ToolbarScroll) {
    tab?.failure?.let { ErrorPage(tab, it) }
    if (tab?.blank != false) Welcome()
    Progress(
        tab?.progress ?: PROGRESS_DONE,
        Modifier
            .align(Alignment.TopCenter)
            .graphicsLayer { translationY = if (edge == Edge.Top) toolbar.visiblePx else 0f },
    )
}

@Composable
private fun BrowserBar(
    browser: Browser,
    toolbar: ToolbarScroll,
    swipe: Swipe,
    hero: Hero,
    panel: Panel?,
    passwords: Opening,
    onOpen: (Panel) -> Unit,
    close: () -> Unit,
) {
    val edge = browser.settings.addressBar
    val tab = browser.tab
    val divider = @Composable {
        HorizontalDivider(thickness = HAIRLINE, color = LocalUiTokens.current.hairline)
    }
    val chromeColor = LocalUiTokens.current.page
    Column(Modifier.onSizeChanged { toolbar.maxHeightPx = it.height }) {
        if (edge == Edge.Bottom) divider()
        when {
            panel == Panel.Find && tab != null -> {
                val findModifier = if (edge == Edge.Bottom) Modifier.windowInsetsPadding(WindowInsets.ime) else Modifier
                Box(Modifier.background(chromeColor).then(findModifier)) {
                    FindBar(tab, onClose = close)
                }
            }
            else -> Box(
                Modifier.graphicsLayer { alpha = hero.barAlpha; translationY = hero.barShift }
                    .background(chromeColor),
            ) {
                val actions = Actions(onType = { onOpen(Panel.Typing) }, onSite = { onOpen(Panel.Site) }, onMenu = { onOpen(Panel.Menu) })
                AddressBar(browser, swipe, hero, actions) {
                    if (browser.settings.menuStyle == MenuStyle.Popup) {
                        MenuPanels(panel, browser, passwords, onOpen = onOpen, onDismiss = close)
                    }
                }
            }
        }
        if (edge == Edge.Top) divider()
    }
}

@Composable
private fun BrowserPanels(browser: Browser, panel: Panel?, passwords: Opening, onOpen: (Panel) -> Unit, close: () -> Unit) {
    val tab = browser.tab
    if (browser.settings.menuStyle == MenuStyle.Sheet) {
        MenuPanels(panel, browser, passwords, onOpen = onOpen, onDismiss = close)
    }
    when (panel) {
        Panel.Typing -> Typing(browser, onDismiss = close)
        Panel.Site -> tab?.let { SiteSheet(browser, it, onDismiss = close) }
        Panel.Reader -> tab?.let { ReaderSheet(browser, it, onDismiss = close) }
        Panel.Settings -> SettingsPanel(browser, onBack = close)
        Panel.Menu, Panel.History, Panel.Bookmarks, Panel.Downloads, Panel.Passwords, Panel.Find, null -> Unit
    }
    tab?.let { Asks(browser, it) }
}

@Composable
private fun MenuPanels(
    panel: Panel?,
    browser: Browser,
    passwords: Opening,
    onOpen: (Panel) -> Unit,
    onDismiss: () -> Unit,
) {
    val settings = browser.settings
    when (panel) {
        Panel.Menu -> MenuSheet(browser, onOpen = onOpen, onDismiss = onDismiss)
        Panel.History -> HistorySheet(browser, onDismiss = onDismiss)
        Panel.Bookmarks -> BookmarksSheet(browser, onDismiss = onDismiss)
        Panel.Downloads -> DownloadsSheet(browser.downloads, onDismiss = onDismiss, settings.menuStyle, settings.menuSide, settings.addressBar)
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
private fun Asks(browser: Browser, tab: Tab) {
    tab.prompts.current?.let { PromptView(it, site = Uri.parse(tab.url).host ?: "This page", upload = { picked -> browser.uploads.copy(tab.id, picked) }) }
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
private fun Welcome() {
    Box(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background), contentAlignment = Alignment.Center) {
        Image(
            painterResource(R.drawable.ic_launcher_foreground),
            contentDescription = null,
            colorFilter = ColorFilter.tint(MaterialTheme.colorScheme.onSurface.copy(alpha = WELCOME_ALPHA)),
            modifier = Modifier.size(160.dp),
        )
    }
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
