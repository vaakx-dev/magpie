package app.magpie.browser.browser

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.TextAction
import java.net.URI
import org.mozilla.geckoview.WebRequestError

internal enum class Failure(val title: String, val detail: String) {
    Offline("You’re offline", "Check your connection and try again."),
    Dns("Site not found", "Check the address or try again later."),
    Tls("Connection isn’t secure", "The site’s identity or encryption couldn’t be verified."),
    HttpsOnly("HTTPS isn’t available", "An HTTP connection could expose what you send and receive."),
    Other("Page unavailable", "Check the address and try again."),
}

internal fun classify(code: Int): Failure = when (code) {
    WebRequestError.ERROR_OFFLINE -> Failure.Offline
    WebRequestError.ERROR_UNKNOWN_HOST, WebRequestError.ERROR_UNKNOWN_PROXY_HOST -> Failure.Dns
    WebRequestError.ERROR_SECURITY_SSL, WebRequestError.ERROR_SECURITY_BAD_CERT, WebRequestError.ERROR_BAD_HSTS_CERT -> Failure.Tls
    WebRequestError.ERROR_HTTPS_ONLY -> Failure.HttpsOnly
    else -> Failure.Other
}

internal class LoadFailure(private val address: String, val reason: Failure) {
    val canProceed: Boolean get() {
        if (reason != Failure.HttpsOnly) return false
        val uri = runCatching { URI(address) }.getOrNull() ?: return false
        return uri.scheme in setOf("http", "https") && uri.host != null && uri.rawUserInfo == null
    }
}

@Composable
internal fun ErrorPage(tab: Tab, failure: LoadFailure) {
    Surface(Modifier.fillMaxSize()) {
        Column(
            Modifier.verticalScroll(rememberScrollState()).padding(28.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
        ) {
            Text(failure.reason.title, style = MaterialTheme.typography.headlineSmall)
            Text(failure.reason.detail, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                SolidButton("Retry", tab::reload)
                TextAction("Go back", tab::leaveError)
            }
            if (failure.canProceed) TextAction("Proceed with HTTP", tab::proceed)
        }
    }
}
