package app.magpie.browser.prompt

import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import app.magpie.browser.theme.Dialog
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.Message
import app.magpie.browser.theme.SecretField
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.ToggleEntry
import org.mozilla.geckoview.AllowOrDeny
import org.mozilla.geckoview.GeckoSession.PromptDelegate.AlertPrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.AuthPrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.BeforeUnloadPrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.ButtonPrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.ChoicePrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.FilePrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.TextPrompt

private fun AuthPrompt.passwordOnly(): Boolean = authOptions.flags and AuthPrompt.AuthOptions.Flags.ONLY_PASSWORD != 0

@Composable
private fun ScriptMessage(prompt: Prompt, message: String?) {
    message?.let { Message(it) }
    prompt.escape?.let { limit ->
        ToggleEntry(null, "Prevent more dialogs from this page", limit.blocked, onChange = { limit.blocked = it })
    }
}

@Composable
private fun Alert(prompt: Prompt, request: AlertPrompt, site: String) {
    Dialog(
        title = request.title ?: "$site says",
        onDismiss = prompt::dismiss,
        confirm = { SolidButton("OK", onClick = prompt::dismiss) },
        body = { ScriptMessage(prompt, request.message) },
    )
}

@Composable
private fun Question(prompt: Prompt, request: ButtonPrompt, site: String) {
    Dialog(
        title = request.title ?: "$site says",
        onDismiss = prompt::dismiss,
        confirm = { SolidButton("OK", onClick = { prompt.answer(request.confirm(ButtonPrompt.Type.POSITIVE)) }) },
        cancel = { TextAction("Cancel", onClick = { prompt.answer(request.confirm(ButtonPrompt.Type.NEGATIVE)) }) },
        body = { ScriptMessage(prompt, request.message) },
    )
}

@Composable
private fun Input(prompt: Prompt, request: TextPrompt, site: String) {
    val text = rememberTextFieldState(request.defaultValue.orEmpty())
    val submit = { prompt.answer(request.confirm(text.text.toString())) }
    Dialog(
        title = request.title ?: "$site says",
        onDismiss = prompt::dismiss,
        confirm = { SolidButton("OK", onClick = submit) },
        cancel = { TextAction("Cancel", onClick = prompt::dismiss) },
    ) {
        ScriptMessage(prompt, request.message)
        Field(text, null, onDone = submit)
    }
}

@Composable
private fun SignIn(prompt: Prompt, request: AuthPrompt) {
    val username = rememberTextFieldState(request.authOptions.username.orEmpty())
    val password = rememberTextFieldState(request.authOptions.password.orEmpty())
    val passwordOnly = request.passwordOnly()
    val submit = {
        val response = if (passwordOnly) request.confirm(password.text.toString())
        else request.confirm(username.text.toString(), password.text.toString())
        prompt.answer(response)
    }
    Dialog(
        title = request.title ?: "Sign in",
        onDismiss = prompt::dismiss,
        confirm = { SolidButton("Sign in", onClick = submit) },
        cancel = { TextAction("Cancel", onClick = prompt::dismiss) },
    ) {
        request.message?.let { Message(it) }
        if (!passwordOnly) Field(username, "Username")
        SecretField(password, "Password")
    }
}

@Composable
private fun Leave(prompt: Prompt, request: BeforeUnloadPrompt) {
    Dialog(
        title = "Leave this page?",
        onDismiss = prompt::dismiss,
        confirm = { SolidButton("Leave", onClick = { prompt.answer(request.confirm(AllowOrDeny.ALLOW)) }) },
        cancel = { TextAction("Stay", onClick = { prompt.answer(request.confirm(AllowOrDeny.DENY)) }) },
    ) { Message("Changes you made may not be saved.") }
}

@Composable
fun PromptView(prompt: Prompt, site: String, upload: Upload) = key(prompt) {
    when (val request = prompt.request) {
        is AlertPrompt -> Alert(prompt, request, site)
        is ButtonPrompt -> Question(prompt, request, site)
        is TextPrompt -> Input(prompt, request, site)
        is AuthPrompt -> SignIn(prompt, request)
        is BeforeUnloadPrompt -> Leave(prompt, request)
        is ChoicePrompt -> ChoiceSheet(prompt, request)
        is FilePrompt -> FilePicker(prompt, request, upload)
    }
}
