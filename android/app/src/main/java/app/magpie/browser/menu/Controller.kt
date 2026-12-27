package app.magpie.browser.menu

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager
import androidx.core.net.toUri
import androidx.compose.runtime.MutableState
import androidx.compose.material.icons.automirrored.outlined.OpenInNew
import app.magpie.browser.MainActivity
import app.magpie.browser.browser.Tab
import java.util.UUID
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
import app.magpie.browser.space.ordinary

val Command.icon: ImageVector
    get() = when (this) {
        Address -> Icons.Outlined.Language
        Menu -> Icons.Outlined.MoreHoriz
        Hide -> Icons.Outlined.VisibilityOff
        TextSize -> Icons.Outlined.FormatSize
        Lock -> Icons.Outlined.Lock
        AddPage -> Icons.Outlined.AddToPhotos
        Website -> Icons.Outlined.Tune
        OpenApp -> Icons.AutoMirrored.Outlined.OpenInNew
        History -> Icons.Outlined.History
        Bookmarks -> Icons.Outlined.Bookmarks
        Downloads -> Icons.Outlined.Download
        Saved -> Icons.Outlined.PlayArrow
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
    val utility: MutableState<Command?>,
) {
    private val tab get() = browser.tab
    val page get() = tab?.takeUnless { it.blank }
    private val settings get() = browser.settings
    private val loading get() = page?.let { it.progress < PROGRESS_DONE } == true
    val bookmark get() = page?.takeIf { browser.space.ordinary && it.space.ordinary }?.let { current -> browser.favorites.list.find { it.url == current.url } }
    private val saved get() = bookmark != null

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
        Hide -> page?.canHide == true
        Website, Dark -> page?.let { Site.of(it.url) } != null
        TextSize, Lock -> page != null
        Save, AddPage, OpenApp -> browser.space.ordinary && page?.space?.ordinary == true
        History, Saved, Bookmarks -> browser.space.ordinary
        Print, Share, CopyUrl -> activity != null && page != null
        Reload, Reader, Desktop, Find -> page != null
        else -> true
    }

    fun checked(action: Command): Boolean? = when (action) {
        Pin -> tab?.pinned == true
        Hide -> page?.hiding == true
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
            AddPage, Lock, TextSize -> {
                utility.value = action
                open(Panel.Menu)
            }
            Hide -> current?.toggleHiding()
            Website -> open(Panel.Site)
            History -> open(Panel.History)
            Bookmarks -> open(Panel.Bookmarks)
            Downloads -> open(Panel.Downloads)
            Saved -> open(Panel.Saved)
            OpenApp -> current?.let {
                val app = browser.apps.resolveWebApp(it.url)
                if (app == null || !browser.apps.open(it.url, app.packageName)) browser.apps.unavailable()
                else dismiss()
            }
            Passwords -> open(Panel.Passwords)
            Settings -> open(Panel.Settings)
            Find -> open(Panel.Find)
            Pin -> current?.let(browser::togglePin)
            Reader -> current?.toggleReader()
            Desktop -> current?.toggleDesktop()
            Dark -> current?.let { Site.of(it.url)?.let { site -> settings.forceDark = settings.forceDark.toggle(site, current.retention) } }
            Save -> current?.let {
                val undo = browser.favorites.toggle(it.url, it.title)
                if (undo != null) browser.toast.show("Removed from bookmarks", "Undo", undo)
            }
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
                    copy(activity, "Link", current.url, if (current.space.ordinary) Content.Plain else Content.Secret)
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

internal fun shortcut(context: Context, page: Tab): Boolean {
    val manager = context.getSystemService(ShortcutManager::class.java) ?: return false
    if (!manager.isRequestPinShortcutSupported) return false
    val intent = Intent(Intent.ACTION_VIEW, page.url.toUri(), context, MainActivity::class.java)
    val shortcut = ShortcutInfo.Builder(context, UUID.randomUUID().toString())
        .setShortLabel(page.label).setIntent(intent).build()
    return manager.requestPinShortcut(shortcut, null)
}
