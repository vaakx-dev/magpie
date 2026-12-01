package app.magpie.browser.password

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.Login
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.Key
import androidx.compose.material.icons.outlined.Person
import androidx.compose.material.icons.outlined.Timer
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Tab
import app.magpie.browser.clipboard.Content
import app.magpie.browser.clipboard.copy
import app.magpie.browser.theme.Choices
import app.magpie.browser.theme.Confirmation
import app.magpie.browser.theme.Entry
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.SecretField
import app.magpie.browser.theme.Section
import app.magpie.browser.theme.Sheet
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.Title
import kotlinx.coroutines.launch

private val LIST_MAX_HEIGHT = 360.dp

@Composable
private fun Busy(busy: Boolean) {
    if (!busy) return
    LinearProgressIndicator(
        color = MaterialTheme.colorScheme.onSurface,
        trackColor = Color.Transparent,
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
    )
}

@Composable
private fun Problem(error: String) {
    if (error.isNotEmpty()) Note(error)
}

@Composable
private fun Action(label: String, enabled: Boolean, onClick: () -> Unit) {
    SolidButton(label, onClick, Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 8.dp), enabled)
}

@Composable
private fun SignIn(status: Status, busy: Boolean, onSignIn: (String, String, String) -> Unit) {
    var server by remember { mutableStateOf(Server.UnitedStates) }
    val selfHosted = rememberTextFieldState()
    val email = rememberTextFieldState(status.email)
    val password = rememberTextFieldState()
    val address = if (server == Server.SelfHosted) selfHosted.text.trim().toString() else server.address
    val ready = !busy && address.isNotEmpty() && email.text.isNotBlank() && password.text.isNotEmpty()
    val submit = { if (ready) onSignIn(address, email.text.trim().toString(), password.text.toString()) }
    Note("Sign in to Bitwarden to fill your logins on any site.")
    Choices(Server.entries, server, Server::label) { server = it }
    if (server == Server.SelfHosted) Field(selfHosted, "Server address", KeyboardType.Uri)
    Field(email, "Email", KeyboardType.Email)
    SecretField(password, "Master password", onDone = submit)
    Problem(status.error)
    Action("Sign in", enabled = ready, onClick = submit)
}

private fun hint(method: Method): String = when (method) {
    Method.Authenticator -> "Enter the 6-digit code from your authenticator app."
    Method.Email -> "Enter the code Bitwarden emailed you."
    Method.YubiKey -> "Insert or tap your YubiKey to fill in its code."
    Method.NewDevice -> "Bitwarden emailed you a code to confirm this device."
}

private fun keyboard(method: Method): KeyboardType = if (method == Method.YubiKey) KeyboardType.Password else KeyboardType.Number

@Composable
private fun TwoStep(
    status: Status,
    busy: Boolean,
    emailSent: Boolean,
    onAnswer: (Method, String) -> Unit,
    onSendEmail: () -> Unit,
    onCancel: () -> Unit,
) {
    var method by remember(status.methods) { mutableStateOf(status.methods.first()) }
    val code = rememberTextFieldState()
    val ready = !busy && code.text.isNotBlank()
    val submit = { if (ready) onAnswer(method, code.text.trim().toString()) }
    Section("Two-step login")
    if (status.methods.size > 1) Choices(status.methods, method, Method::label) { method = it }
    Note(if (method == Method.Email && emailSent) "Code sent. Check your email." else hint(method))
    Field(code, "Verification code", keyboard(method), onDone = submit)
    Problem(status.error)
    Action("Verify", enabled = ready, onClick = submit)
    Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp), horizontalArrangement = Arrangement.SpaceBetween) {
        TextAction("Cancel", onCancel, enabled = !busy)
        if (method == Method.Email) TextAction("Send email code", onSendEmail, enabled = !busy)
    }
}

@Composable
private fun Unlock(
    status: Status,
    busy: Boolean,
    onUnlock: (String) -> Unit,
    onSignOut: () -> Unit,
) {
    val password = rememberTextFieldState()
    val focus = remember { FocusRequester() }
    val ready = !busy && password.text.isNotEmpty()
    val submit = { if (ready) onUnlock(password.text.toString()) }
    LaunchedEffect(Unit) { focus.requestFocus() }
    Note("Locked · ${status.email}")
    SecretField(password, "Master password", Modifier.focusRequester(focus), onDone = submit)
    Problem(status.error)
    Action("Unlock", enabled = ready, onClick = submit)
    TextAction("Sign out", onSignOut, Modifier.padding(horizontal = 12.dp), enabled = !busy)
}

private class LoginActions(val copySecret: (String, String) -> Unit, val copyCode: (Login) -> Unit)

@Composable
private fun LoginEntry(login: Login, actions: LoginActions, fill: ((Login) -> Unit)?) {
    val copyPassword = { actions.copySecret("Password", login.password) }
    Entry(null, login.name, detail = login.username, onClick = fill?.let { { it(login) } } ?: copyPassword) {
        fill?.let { IconAction(Icons.AutoMirrored.Outlined.Login, "Fill", onClick = { it(login) }) }
        if (login.username.isNotEmpty()) {
            IconAction(Icons.Outlined.Person, "Copy username", onClick = { actions.copySecret("Username", login.username) })
        }
        IconAction(Icons.Outlined.Key, "Copy password", onClick = copyPassword)
        if (login.totp.isNotEmpty()) IconAction(Icons.Outlined.Timer, "Copy verification code", onClick = { actions.copyCode(login) })
    }
}

private fun LazyListScope.group(title: String, logins: List<Login>, empty: String, actions: LoginActions, fill: ((Login) -> Unit)?) {
    item(key = title) {
        Section(title)
        if (logins.isEmpty()) Note(empty)
    }
    items(logins, key = { "$title/${it.id}" }) { LoginEntry(it, actions, fill) }
}

@Composable
private fun Account(status: Status, onGenerate: () -> Unit, onLock: () -> Unit, onSignOut: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().padding(start = GUTTER, end = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Text(status.email, Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        TextAction("Generate", onGenerate)
        TextAction("Lock", onLock)
        TextAction("Sign out", onSignOut)
    }
}

@Composable
private fun Logins(vault: Vault, page: Tab?, status: Status, onFill: (Tab, Login) -> Unit, onLock: () -> Unit, onSignOut: () -> Unit) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val site = page?.url.orEmpty()
    val search = rememberTextFieldState()
    val query = search.text.trim().toString()
    var matches by remember { mutableStateOf(emptyList<Login>()) }
    var results by remember { mutableStateOf(emptyList<Login>()) }
    var generated by remember { mutableStateOf("") }
    val copySecret = { label: String, secret: String -> copy(context, label, secret, Content.Secret) }
    fun copyCode(login: Login) {
        scope.launch { vault.totp(login.totp).takeIf { it.isNotEmpty() }?.let { copySecret("Verification code", it) } }
    }
    val actions = LoginActions(copySecret, ::copyCode)
    val fill = page?.let { tab -> { login: Login -> onFill(tab, login) } }
    LaunchedEffect(site) { matches = if (site.isEmpty()) emptyList() else vault.matches(site) }
    LaunchedEffect(query) { results = if (query.isEmpty()) emptyList() else vault.search(query) }

    Account(status, onGenerate = { scope.launch { vault.generatePassword()?.let { generated = it } } }, onLock, onSignOut)
    if (generated.isNotEmpty()) {
        Entry(Icons.Outlined.Key, generated, detail = "Generated password", onClick = { copySecret("Password", generated) }) {
            Icon(Icons.Outlined.ContentCopy, "Copy generated password")
        }
    }
    Field(search, "Search vault")
    LazyColumn(Modifier.heightIn(max = LIST_MAX_HEIGHT)) {
        if (page != null) group("For this site", matches, "No logins for this site.", actions, fill)
        if (query.isNotEmpty()) group("Results", results, "No matches.", actions, fill = null)
    }
}

@Composable
fun PasswordSheet(browser: Browser, onDismiss: () -> Unit) {
    val vault = browser.vault
    val scope = rememberCoroutineScope()
    var status by remember { mutableStateOf<Status?>(null) }
    var busy by remember { mutableStateOf(false) }
    var emailSent by remember { mutableStateOf(false) }
    var signingOut by remember { mutableStateOf(false) }
    fun run(call: suspend () -> Status) {
        scope.launch {
            busy = true
            status = call()
            busy = false
        }
    }
    fun signedIn(reply: Status): Status {
        if (reply.lock == Lock.Unlocked) browser.settings.passwordService = Service.BuiltIn
        return reply
    }
    LaunchedEffect(Unit) { status = vault.status() }

    Sheet(onDismiss) {
        Title("Passwords")
        Busy(busy || status == null)
        val current = status ?: return@Sheet
        when (current.lock) {
            Lock.Unavailable -> Note(current.error.ifEmpty { "Bitwarden needs Magpie's core library, which isn't in this build." })
            Lock.SignedOut -> SignIn(current, busy) { server, email, password -> run { signedIn(vault.signIn(server, email, password)) } }
            Lock.Challenged -> TwoStep(
                current,
                busy,
                emailSent,
                onAnswer = { method, code -> run { signedIn(vault.answer(method, code)) } },
                onSendEmail = { run { vault.sendEmailCode().also { emailSent = it.error.isEmpty() } } },
                onCancel = { run { vault.lock() } },
            )
            Lock.Locked -> Unlock(
                current,
                busy,
                onUnlock = { password -> run { vault.unlock(password) } },
                onSignOut = { signingOut = true },
            )
            Lock.Unlocked -> Logins(
                vault,
                browser.tab?.takeUnless { it.blank },
                current,
                onFill = { tab, login ->
                    tab.fill(login)
                    onDismiss()
                },
                onLock = { run { vault.lock() } },
                onSignOut = { signingOut = true },
            )
        }
    }
    if (!signingOut) return
    Confirmation(
        "Sign out of Bitwarden?",
        "Magpie forgets your vault on this device. You'll need your master password to sign in again.",
        "Sign out",
        onConfirm = {
            signingOut = false
            run { vault.signOut() }
        },
        onDismiss = { signingOut = false },
    )
}
