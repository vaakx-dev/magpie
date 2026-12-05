package app.magpie.browser.password

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.outlined.AutoAwesome
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Tab
import app.magpie.browser.theme.Chip
import app.magpie.browser.theme.Emphasis
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.SecretField
import app.magpie.browser.theme.host
import kotlinx.coroutines.launch

@Composable
internal fun Back(onBack: () -> Unit) = IconAction(Icons.AutoMirrored.Outlined.ArrowBack, "Back", onClick = onBack)

@Composable
private fun Value(label: String, value: String, onCopy: () -> Unit, trailing: String = "") {
    Row(
        Modifier.fillMaxWidth().padding(start = GUTTER, end = 8.dp, top = 6.dp, bottom = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(label, style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Text(value, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodyLarge)
        }
        if (trailing.isNotEmpty()) Text(trailing, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        IconAction(Icons.Outlined.ContentCopy, "Copy ${label.lowercase()}", onClick = onCopy)
    }
}

@Composable
fun AddLogin(browser: Browser, page: Tab?, password: String, onBack: () -> Unit, onSaved: (NewLogin) -> Unit) {
    val scope = rememberCoroutineScope()
    val website = rememberTextFieldState(page?.url?.let(::origin).orEmpty())
    val name = rememberTextFieldState(page?.let { host(it.url) }.orEmpty())
    val username = rememberTextFieldState()
    val secret = rememberTextFieldState(password)
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf("") }
    val ready = !busy && name.text.isNotBlank() && secret.text.isNotEmpty()
    val login = NewLogin(name.text.trim().toString(), username.text.trim().toString(), secret.text.toString(), website.text.trim().toString())
    val save: () -> Unit = {
        scope.launch {
            busy = true
            error = browser.autofill.save(login)
            busy = false
            if (error.isEmpty()) onSaved(login)
        }
    }
    Header("New login", "Saved to your Bitwarden vault", leading = { Back(onBack) })
    Busy(busy)
    Field(website, "Website", keyboard = KeyboardType.Uri)
    Field(name, "Name")
    Field(username, "Username or email", keyboard = KeyboardType.Email)
    SecretField(secret, "Password")
    Row(Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 4.dp)) {
        Chip("Generate", Emphasis.Plain, { secret.setTextAndPlaceCursorAtEnd(browser.autofill.generate()) }, Icons.Outlined.AutoAwesome)
    }
    Problem(error)
    Action(if (page == null) "Save" else "Save & fill", enabled = ready, onClick = save)
}

@Composable
fun LoginDetail(browser: Browser, login: Login, fill: ((Login) -> Unit)?, onBack: () -> Unit) {
    val autofill = browser.autofill
    val scope = rememberCoroutineScope()
    val secret = rememberTextFieldState(login.password)
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf("") }
    val changed = secret.text.toString() != login.password
    val code = if (login.totp.isEmpty()) null else liveCode(browser.vault, login.totp)
    val update: () -> Unit = {
        scope.launch {
            busy = true
            error = autofill.update(login, secret.text.toString())
            busy = false
            if (error.isEmpty()) onBack()
        }
    }
    Header(login.name, host(login.uri), leading = { Back(onBack) }) {
        fill?.let { Chip("Fill", Emphasis.Primary, { it(login) }) }
    }
    Busy(busy)
    if (login.username.isNotEmpty()) Value("Username", login.username, { autofill.copy("Username", login.username) })
    if (login.uri.isNotEmpty()) Value("Website", login.uri, { autofill.copy("Website", login.uri) })
    code?.let { Value("Verification code", spaced(it.digits), { autofill.copyCode(login) }, trailing = "${it.remainingSecs}s") }
    SecretField(secret, "Password")
    Row(Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Chip("Copy", Emphasis.Plain, { autofill.copy("Password", secret.text.toString()) }, Icons.Outlined.ContentCopy)
        Chip("Generate", Emphasis.Plain, { secret.setTextAndPlaceCursorAtEnd(autofill.generate()) }, Icons.Outlined.AutoAwesome)
    }
    Problem(error)
    Action("Save password", enabled = changed && !busy && secret.text.isNotEmpty(), onClick = update)
}
