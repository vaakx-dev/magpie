package app.magpie.browser.context

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import app.magpie.browser.browser.Browser
import app.magpie.browser.clipboard.Content
import app.magpie.browser.clipboard.copy
import app.magpie.browser.favicon.Origin
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import app.magpie.browser.space.ordinary
import app.magpie.browser.theme.Sheet
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.TextAction
import org.mozilla.geckoview.AllowOrDeny
import org.mozilla.geckoview.GeckoResult
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoSession.NavigationDelegate.LoadRequest
import org.mozilla.geckoview.GeckoSession.PermissionDelegate.ContentPermission
import org.mozilla.geckoview.GeckoSession.ProgressDelegate.SecurityInformation
import org.mozilla.geckoview.GeckoSessionSettings
import org.mozilla.geckoview.GeckoView
import java.util.UUID

internal class Peek(val space: Space, address: String) {
    val contextId = UUID.randomUUID().toString()
    var url by mutableStateOf<String?>(address); private set

    var canGoBack = false
    var secure by mutableStateOf(false)

    fun back(goBack: () -> Unit, leave: () -> Unit) {
        if (url == null) return
        if (canGoBack) return goBack()
        dismiss()
        leave()
    }

    fun navigate(address: String?) {
        if (url != null && address != null && Origin.of(address) != null) url = address
    }

    fun dismiss() {
        url = null
    }

    fun promote(destination: Space = space, open: (Space, String) -> Unit) {
        if (space.ordinary != destination.ordinary) return
        val target = url ?: return
        dismiss()
        open(destination, target)
    }
}

private class Navigation(private val peek: Peek) : GeckoSession.NavigationDelegate, GeckoSession.ProgressDelegate {
    override fun onCanGoBack(session: GeckoSession, canGoBack: Boolean) {
        peek.canGoBack = canGoBack
    }

    override fun onPageStart(session: GeckoSession, url: String) {
        peek.secure = false
    }

    override fun onSecurityChange(session: GeckoSession, securityInfo: SecurityInformation) {
        peek.secure = securityInfo.isSecure
    }

    override fun onLoadRequest(session: GeckoSession, request: LoadRequest): GeckoResult<AllowOrDeny> =
        if (Origin.of(request.uri) != null) GeckoResult.allow() else GeckoResult.deny()

    override fun onLocationChange(session: GeckoSession, url: String?, perms: MutableList<ContentPermission>, hasUserGesture: Boolean) {
        peek.navigate(url)
    }
}

@Composable
internal fun PeekSheet(browser: Browser, peek: Peek) {
    val url = peek.url ?: return
    val context = LocalContext.current
    Preview(browser, peek, onDismiss = peek::dismiss) {
        Text(url, Modifier.padding(horizontal = 16.dp), style = MaterialTheme.typography.bodyMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Row(Modifier.fillMaxWidth().padding(12.dp), horizontalArrangement = Arrangement.SpaceBetween) {
            TextAction("Copy URL", {
                val sensitivity = if (peek.space.profile == Profile.Private) Content.Secret else Content.Plain
                copy(context, "Link", url, sensitivity)
                browser.toast.show("Link copied")
            })
            SolidButton("Open in Tab", { peek.promote { space, target -> browser.open(space)?.load(target) } })
        }
    }
}

@Composable
internal fun Preview(
    browser: Browser,
    peek: Peek,
    onDismiss: () -> Unit,
    onLeave: (() -> Unit)? = null,
    header: @Composable () -> Unit,
) {
    val url = peek.url ?: return
    key(peek) {
        val runtime = browser.engine.runtime
        val session = remember {
            val settings = GeckoSessionSettings.Builder()
                .usePrivateMode(true)
                .contextId(peek.contextId)
                .useTrackingProtection(browser.settings.privacy.trackingProtection)
                .build()
            val navigation = Navigation(peek)
            GeckoSession(settings).apply {
                navigationDelegate = navigation
                progressDelegate = navigation
            }
        }
        DisposableEffect(session) {
            session.open(runtime)
            session.loadUri(url)
            onDispose {
                session.navigationDelegate = null
                session.progressDelegate = null
                session.close()
                runtime.storageController.clearDataForSessionContext(peek.contextId)
                peek.dismiss()
            }
        }
        val onBack = onLeave?.let { leave -> { peek.back({ session.goBack() }, leave) } }
        Sheet(onDismiss, onBack) {
            header()
            AndroidView(
                factory = { GeckoView(it) },
                update = { if (it.session != session) it.setSession(session) },
                onRelease = { it.releaseSession() },
                modifier = Modifier.fillMaxWidth().fillMaxHeight(0.78f),
            )
        }
    }
}
