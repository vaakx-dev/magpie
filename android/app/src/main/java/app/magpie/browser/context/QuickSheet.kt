package app.magpie.browser.context

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.Layers
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.NoEncryption
import androidx.compose.material.icons.outlined.Share
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.clipboard.Content
import app.magpie.browser.clipboard.copy
import app.magpie.browser.external.shareUrl
import app.magpie.browser.favicon.Origin
import app.magpie.browser.space.Space
import app.magpie.browser.space.ordinary
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.IconAction

@Composable
private fun OpenInSpace(spaces: List<Space>, promote: (Space) -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        IconAction(Icons.Outlined.Layers, "Open in Space", { expanded = true })
        DropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
            shape = CARD_SHAPE,
            containerColor = MaterialTheme.colorScheme.surface,
            tonalElevation = 0.dp,
        ) {
            spaces.forEach { space ->
                DropdownMenuItem(text = { Text("Open in ${space.name}") }, onClick = {
                    expanded = false
                    promote(space)
                })
            }
        }
    }
}

@Composable
internal fun QuickSheet(browser: Browser, peek: Peek, onFinish: (leave: Boolean) -> Unit) {
    val url = peek.url ?: return
    val context = LocalContext.current
    val close = {
        peek.dismiss()
        onFinish(true)
    }
    Preview(browser, peek, close, onLeave = { onFinish(true) }) {
        Row(Modifier.fillMaxWidth().padding(start = 16.dp, end = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            if (peek.secure) {
                Icon(Icons.Outlined.Lock, "Secure connection", Modifier.size(16.dp))
            } else {
                Icon(Icons.Outlined.NoEncryption, "Not secure", Modifier.size(16.dp))
            }
            Text(
                Origin.of(url)?.address.orEmpty(),
                Modifier.weight(1f).padding(start = 6.dp),
                style = MaterialTheme.typography.bodyMedium,
                maxLines = 1,
                overflow = TextOverflow.StartEllipsis,
            )
            IconAction(Icons.Outlined.ContentCopy, "Copy URL", {
                copy(context, "Link", url, Content.Secret)
                browser.toast.show("Link copied")
            })
            IconAction(Icons.Outlined.Share, "Share", { shareUrl(context, url) })
            if (peek.space.ordinary) OpenInSpace(browser.spaces.saved) { target ->
                peek.promote(target, browser::promote)
                onFinish(false)
            }
            IconAction(Icons.Outlined.Close, "Close Quick Sheet", close)
        }
    }
}
