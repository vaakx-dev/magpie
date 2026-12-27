package app.magpie.browser.menu

import android.app.Activity
import android.view.HapticFeedbackConstants
import app.magpie.browser.clipboard.Content
import app.magpie.browser.clipboard.copy
import app.magpie.browser.external.shareUrl
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.automirrored.outlined.ArrowForward
import androidx.compose.material.icons.automirrored.outlined.ChromeReaderMode
import androidx.compose.material.icons.outlined.*
import androidx.compose.ui.graphics.vector.ImageVector
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.PROGRESS_DONE
import app.magpie.browser.browser.Panel
import app.magpie.browser.browser.printPage
import app.magpie.browser.menu.Command.*
import app.magpie.browser.site.Site

val Command.icon: ImageVector
    get() = when (this) {
        Address -> Icons.Outlined.Language
        Menu -> Icons.Outlined.Menu
        Tabs -> Icons.Outlined.Tab
        Back -> Icons.AutoMirrored.Outlined.ArrowBack
        Forward -> Icons.AutoMirrored.Outlined.ArrowForward
        Reload -> Icons.Outlined.Refresh
        Save -> Icons.Outlined.StarBorder
        Share -> Icons.Outlined.Share
        CopyUrl -> Icons.Outlined.ContentCopy
        NewTab -> Icons.Outlined.Add
        Private -> Icons.Outlined.VisibilityOff
        Pin -> Icons.Outlined.PushPin
        Reader -> Icons.AutoMirrored.Outlined.ChromeReaderMode
        Dark -> Icons.Outlined.DarkMode
        Desktop -> Icons.Outlined.DesktopWindows
        Find -> Icons.Outlined.Search
        Print -> Icons.Outlined.Print
        Passwords -> Icons.Outlined.Key
        Settings -> Icons.Outlined.Settings
        Close -> Icons.Outlined.Close
    }

class Controller(
    val browser: Browser,
    private val activity: Activity?,
    val open: (Panel) -> Unit,
    private val dismiss: () -> Unit,
    private val tabs: () -> Unit,
) {
    private val tab get() = browser.tab
    val page get() = tab?.takeUnless { it.blank }
    private val settings get() = browser.settings
    private val loading get() = page?.let { it.progress < PROGRESS_DONE } == true
    val saved get() = page?.let { browser.favorites.contains(it.url) } == true

    fun label(action: Command) = if (action == Reload && loading) "Stop" else action.label

    fun icon(action: Command) = when {
        action == Reload && loading -> Icons.Outlined.Close
        action == Save && saved -> Icons.Outlined.Star
        else -> action.icon
    }

    fun enabled(action: Command) = when (action) {
        Back -> tab?.canGoBack == true
        Forward -> tab?.canGoForward == true
        Close, Pin -> tab != null
        Dark -> page?.let { Site.of(it.url) } != null
        Print, Share, CopyUrl -> activity != null && page != null
        Reload, Save, Reader, Desktop, Find -> page != null
        else -> true
    }

    fun checked(action: Command): Boolean? = when (action) {
        Pin -> tab?.pinned == true
        Save -> saved
        Reader -> page?.inReaderMode == true
        Desktop -> page?.desktop == true
        Dark -> page?.let { current -> Site.of(current.url)?.let { settings.forceDark.on(it, current.retention) } } == true
        else -> null
    }

    fun run(action: Command) {
        if (!browser.lock.allows(action) || !enabled(action)) return
        val current = tab
        when (action) {
            Address -> open(Panel.Typing)
            Menu -> open(Panel.Menu)
            Passwords -> open(Panel.Passwords)
            Settings -> open(Panel.Settings)
            Find -> open(Panel.Find)
            Pin -> current?.let(browser::togglePin)
            Reader -> current?.toggleReader()
            Desktop -> current?.toggleDesktop()
            Dark -> current?.let { Site.of(it.url)?.let { site -> settings.forceDark = settings.forceDark.toggle(site, current.retention) } }
            Save -> current?.let { browser.favorites.toggle(it.url, it.title) }
            Tabs -> leave(tabs)
            NewTab -> leave { browser.open() }
            Private -> leave { browser.openPrivate() }
            Close -> leave { current?.let(browser::close) }
            Back -> leave { current?.session?.goBack() }
            Forward -> leave { current?.session?.goForward() }
            Reload -> leave { if (loading) current?.session?.stop() else current?.reload() }
            Share -> leave {
                if (activity != null && current != null) shareUrl(activity, current.url)
            }
            CopyUrl -> leave {
                if (activity != null && current != null) {
                    copy(activity, "Link", current.url, Content.Plain)
                    activity.window.decorView.performHapticFeedback(HapticFeedbackConstants.TEXT_HANDLE_MOVE)
                    browser.toast.show("Link copied")
                }
            }
            Print -> leave {
                if (activity != null && current != null) printPage(activity, current, browser.scope, browser.toast::show)
            }
        }
    }

    internal fun leave(action: () -> Unit) {
        dismiss()
        action()
    }
}
