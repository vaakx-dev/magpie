package app.magpie.browser.password

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.Key
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.Notice
import app.magpie.browser.theme.SecretField
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.host
import kotlinx.coroutines.launch

private fun title(change: Change): String = when (change) {
    is Change.Save -> "Save login to Bitwarden?"
    is Change.Update -> "Update password in Bitwarden?"
}

@Composable
private fun PromptCard(autofill: Autofill, change: Change) {
    val scope = rememberCoroutineScope()
    val page = change.submission.page
    val name = rememberTextFieldState(host(page))
    val username = rememberTextFieldState(change.submission.username)
    val password = rememberTextFieldState(change.submission.password)
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf("") }
    fun commit(call: suspend () -> String) = scope.launch {
        busy = true
        error = call()
        busy = false
    }
    val confirm: () -> Unit = {
        when (change) {
            is Change.Save -> commit {
                autofill.save(NewLogin(name.text.trim().toString(), username.text.trim().toString(), password.text.toString(), origin(page)))
            }
            is Change.Update -> commit { autofill.update(change.login, password.text.toString()) }
        }
    }
    Notice {
        Header(title(change), host(page), leading = { IconAvatar(Icons.Outlined.Key) }) {
            IconAction(Icons.Outlined.Close, "Not now", onClick = autofill::dismiss)
        }
        when (change) {
            is Change.Save -> {
                Field(name, "Name")
                Field(username, "Username")
            }
            is Change.Update -> Note("${change.login.name} · ${change.login.username}")
        }
        SecretField(password, "Password")
        Problem(error)
        Row(Modifier.fillMaxWidth().padding(start = 8.dp, end = 16.dp, top = 4.dp, bottom = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            TextAction("Never for this site", { autofill.neverSaveOn(page) })
            Spacer(Modifier.weight(1f))
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                TextAction("Not now", autofill::dismiss)
                SolidButton(if (change is Change.Save) "Save" else "Update", confirm, enabled = !busy && password.text.isNotEmpty())
            }
        }
    }
}

@Composable
fun SavePrompt(autofill: Autofill, modifier: Modifier = Modifier) {
    val change = autofill.prompt ?: return
    key(change) {
        Box(modifier.imePadding()) { PromptCard(autofill, change) }
    }
}
