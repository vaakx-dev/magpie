package app.magpie.browser.menu

import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.automirrored.outlined.ArrowForward
import androidx.compose.material.icons.automirrored.outlined.ChromeReaderMode
import androidx.compose.material.icons.automirrored.outlined.OpenInNew
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Bookmarks
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.DesktopWindows
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.outlined.Key
import androidx.compose.material.icons.outlined.Print
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material.icons.outlined.Remove
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.outlined.Share
import androidx.compose.material.icons.outlined.Star
import androidx.compose.material.icons.outlined.StarBorder
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material.icons.outlined.ZoomIn
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.PROGRESS_DONE
import app.magpie.browser.browser.Panel
import app.magpie.browser.browser.Step
import app.magpie.browser.browser.Tab
import app.magpie.browser.browser.Zoom
import app.magpie.browser.browser.printPage
import app.magpie.browser.clipboard.Content
import app.magpie.browser.clipboard.copy
import app.magpie.browser.external.shareUrl
import app.magpie.browser.settings.Edge
import app.magpie.browser.site.Site
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.MENU_POPUP_WIDTH
import app.magpie.browser.theme.MenuPanel
import app.magpie.browser.theme.Toggle

private val ZOOM_LEVEL_WIDTH = 48.dp
private val ZOOM_BUTTON_SIZE = 36.dp
private val QUICK_BUTTON_HEIGHT = 40.dp
private val QUICK_ICON_SIZE = 18.dp
private val SHEET_INSET = 10.dp

@Composable
private fun QuickAction(
    icon: ImageVector,
    description: String,
    enabled: Boolean,
    highlighted: Boolean = false,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val tint = when {
        !enabled -> colors.outline
        highlighted -> colors.onSurface
        else -> colors.onSurface
    }
    val fill = if (highlighted && enabled) colors.surfaceVariant else Color.Transparent
    Box(
        modifier
            .height(QUICK_BUTTON_HEIGHT)
            .clip(INNER_SHAPE)
            .background(fill)
            .clickable(enabled = enabled, onClickLabel = description, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = description, modifier = Modifier.size(QUICK_ICON_SIZE), tint = tint)
    }
}

@Composable
private fun QuickBar(browser: Browser, tab: Tab?, page: Tab?, onRun: (() -> Unit) -> Unit) {
    val context = LocalContext.current
    val haptics = LocalHapticFeedback.current
    val loading = page != null && page.progress < PROGRESS_DONE
    val bookmarked = page != null && browser.favorites.contains(page.url)
    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = SHEET_INSET, vertical = 2.dp)
            .clip(CONTROL_SHAPE)
            .background(MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f))
            .padding(2.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        QuickAction(
            icon = Icons.AutoMirrored.Outlined.ArrowBack,
            description = "Back",
            enabled = tab?.canGoBack == true,
            modifier = Modifier.weight(1f),
        ) {
            tab?.let { onRun { it.session.goBack() } }
        }
        QuickAction(
            icon = Icons.AutoMirrored.Outlined.ArrowForward,
            description = "Forward",
            enabled = tab?.canGoForward == true,
            modifier = Modifier.weight(1f),
        ) {
            tab?.let { onRun { it.session.goForward() } }
        }
        QuickAction(
            icon = if (loading) Icons.Outlined.Close else Icons.Outlined.Refresh,
            description = if (loading) "Stop" else "Reload",
            enabled = page != null,
            modifier = Modifier.weight(1f),
        ) {
            page?.let { current ->
                onRun { if (loading) current.session.stop() else current.reload() }
            }
        }
        QuickAction(
            icon = if (bookmarked) Icons.Outlined.Star else Icons.Outlined.StarBorder,
            description = if (bookmarked) "Remove bookmark" else "Bookmark page",
            enabled = page != null,
            highlighted = bookmarked,
            modifier = Modifier.weight(1f),
        ) {
            page?.let { current ->
                val wasSaved = browser.favorites.contains(current.url)
                browser.favorites.toggle(current.url, current.title)
                haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                browser.toast.show(if (wasSaved) "Bookmark removed" else "Bookmarked")
            }
        }
        QuickAction(
            icon = Icons.Outlined.ContentCopy,
            description = "Copy URL",
            enabled = page != null,
            modifier = Modifier.weight(1f),
        ) {
            page?.let { current ->
                onRun {
                    copy(context, "Link", current.url, Content.Plain)
                    haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    browser.toast.show("Link copied")
                }
            }
        }
        QuickAction(
            icon = Icons.Outlined.Share,
            description = "Share",
            enabled = page != null,
            modifier = Modifier.weight(1f),
        ) {
            page?.let { current -> onRun { shareUrl(context, current.url) } }
        }
    }
}

@Composable
private fun ZoomButton(icon: ImageVector, description: String, onClick: (() -> Unit)?) {
    val colors = MaterialTheme.colorScheme
    IconButton(enabled = onClick != null, onClick = onClick ?: {}, modifier = Modifier.size(ZOOM_BUTTON_SIZE), shape = CONTROL_SHAPE) {
        Icon(icon, contentDescription = description, Modifier.size(ICON_SIZE), tint = if (onClick != null) colors.onSurface else colors.outline)
    }
}

@Composable
private fun ZoomLevel(zoom: Zoom, onReset: (() -> Unit)?) {
    val colors = MaterialTheme.colorScheme
    Text(
        zoom.toString(),
        color = if (onReset != null) colors.onSurface else colors.outline,
        textAlign = TextAlign.Center,
        style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"),
        modifier = Modifier
            .width(ZOOM_LEVEL_WIDTH)
            .clip(CONTROL_SHAPE)
            .clickable(enabled = onReset != null, onClick = onReset ?: {})
            .padding(vertical = 8.dp),
    )
}

@Composable
private fun ZoomBand(tab: Tab?) {
    val stepper = { step: Step -> tab?.let { { it.zoom(step) } } }
    Line(leading = { Glyph(Icons.Outlined.ZoomIn) }, label = "Text size") {
        Row(verticalAlignment = Alignment.CenterVertically) {
            ZoomButton(Icons.Outlined.Remove, "Zoom out", stepper(Step.Out))
            ZoomLevel(tab?.zoom ?: Zoom.DEFAULT, stepper(Step.Reset))
            ZoomButton(Icons.Outlined.Add, "Zoom in", stepper(Step.In))
        }
    }
}

@Composable
private fun ForceDark(browser: Browser, page: Tab?) {
    val settings = browser.settings
    val forceDark = settings.forceDark
    val site = page?.let { Site.of(it.url) }
    if (page == null || site == null) return Item(Icons.Outlined.DarkMode, "Force dark mode", onClick = null)
    val toggle = { settings.forceDark = forceDark.toggle(site, page.retention) }
    Item(Icons.Outlined.DarkMode, "Force dark mode", onClick = toggle) {
        Toggle(forceDark.on(site, page.retention), onChange = { toggle() })
    }
}

@Composable
fun MenuSheet(browser: Browser, onOpen: (Panel) -> Unit, onDismiss: () -> Unit) {
    val tab = browser.tab
    val page = tab?.takeUnless { it.blank }
    val activity = LocalActivity.current
    val settings = browser.settings
    val run = { action: () -> Unit ->
        action()
        onDismiss()
    }
    val quickBarAtTop = settings.addressBar == Edge.Top
    MenuPanel(settings.menuStyle, settings.menuSide, settings.addressBar, onDismiss, popupWidth = MENU_POPUP_WIDTH) {
        if (quickBarAtTop) {
            QuickBar(browser, tab, page, onRun = run)
            Divider(Modifier.padding(horizontal = SHEET_INSET))
        }
        Column(
            Modifier
                .fillMaxWidth()
                .weight(1f, fill = false)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = SHEET_INSET),
        ) {
            Item(Icons.Outlined.Add, "New Tab", onClick = { run { browser.open() } })
            Item(Icons.Outlined.VisibilityOff, "New Private Tab", onClick = { run { browser.openPrivate() } })
            Divider()
            Item(Icons.Outlined.History, "History", onClick = { onOpen(Panel.History) })
            Item(Icons.Outlined.Bookmarks, "Bookmarks", onClick = { onOpen(Panel.Bookmarks) })
            Item(Icons.Outlined.Download, "Downloads", onClick = { onOpen(Panel.Downloads) })
            Item(Icons.Outlined.Key, "Passwords", onClick = { onOpen(Panel.Passwords) })
            Divider()
            ZoomBand(tab)
            Divider()
            val externalApp = remember(page?.url) { page?.url?.let(browser.apps::resolveWebApp) }
            if (page != null && externalApp != null) {
                Item(
                    Icons.AutoMirrored.Outlined.OpenInNew,
                    "Open in ${externalApp.label}",
                    onClick = {
                        run {
                            if (!browser.apps.open(page.url, externalApp.packageName)) {
                                browser.apps.unavailable()
                            }
                        }
                    },
                )
            }
            Item(Icons.Outlined.Search, "Find in Page", onClick = page?.let { { onOpen(Panel.Find) } })
            Item(Icons.AutoMirrored.Outlined.ChromeReaderMode, "Reader Mode", onClick = page?.let { { run(it::toggleReader) } }) {
                page?.let { current -> Toggle(current.inReaderMode, onChange = { run(current::toggleReader) }) }
            }
            Item(
                Icons.Outlined.Print,
                "Print / Save as PDF",
                onClick = if (page != null && activity != null) {
                    { run { printPage(activity, page, browser.scope, browser.toast::show) } }
                } else {
                    null
                },
            )
            Item(Icons.Outlined.DesktopWindows, "Desktop Site", onClick = page?.let { { run(it::toggleDesktop) } }) {
                page?.let { current -> Toggle(current.desktop, onChange = { run(current::toggleDesktop) }) }
            }
            ForceDark(browser, page)
            Divider()
            Item(Icons.Outlined.Settings, "Settings", onClick = { onOpen(Panel.Settings) })
        }
        if (!quickBarAtTop) {
            Divider(Modifier.padding(horizontal = SHEET_INSET))
            QuickBar(browser, tab, page, onRun = run)
        }
    }
}
