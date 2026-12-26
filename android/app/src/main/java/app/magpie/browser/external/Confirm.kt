package app.magpie.browser.external

import androidx.compose.runtime.Composable
import app.magpie.browser.theme.Confirmation

@Composable
fun AppLinkPrompt(appName: String, onOpen: () -> Unit, onDismiss: () -> Unit) =
    Confirmation(
        title = "Open in $appName?",
        text = "This page wants to open a link in $appName.",
        action = "Open",
        onConfirm = onOpen,
        onDismiss = onDismiss,
    )
