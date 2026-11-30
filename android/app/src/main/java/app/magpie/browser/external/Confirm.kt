package app.magpie.browser.external

import androidx.compose.runtime.Composable
import app.magpie.browser.theme.Confirmation

@Composable
fun AppLinkPrompt(onOpen: () -> Unit, onDismiss: () -> Unit) =
    Confirmation(
        title = "Open another app?",
        text = "This page wants to open a link outside Magpie.",
        action = "Open",
        onConfirm = onOpen,
        onDismiss = onDismiss,
    )
