package app.magpie.browser.password

import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Fingerprint
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.magpie.browser.theme.Choices
import app.magpie.browser.theme.Emphasis
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.Chip
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.SecretField
import app.magpie.browser.theme.TextAction

@Composable
private fun Label(text: String) {
    Text(
        text,
        modifier = Modifier.padding(start = GUTTER, end = GUTTER, top = 8.dp),
        style = MaterialTheme.typography.labelMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

@Composable
fun SignIn(status: Status, busy: Boolean, onSignIn: (String, String, String) -> Unit) {
    var server by remember { mutableStateOf(Server.UnitedStates) }
    val selfHosted = rememberTextFieldState()
    val email = rememberTextFieldState(status.email)
    val password = rememberTextFieldState()
    val address = if (server == Server.SelfHosted) selfHosted.text.trim().toString() else server.address
    val ready = !busy && address.isNotEmpty() && email.text.isNotBlank() && password.text.isNotEmpty()
    val submit = { if (ready) onSignIn(address, email.text.trim().toString(), password.text.toString()) }
    Header("Connect Bitwarden", "Fill logins and codes on any site", leading = { IconAvatar(Icons.Outlined.Shield) })
    Busy(busy)
    Label("Server")
    Choices(Server.entries, server, Server::label) { server = it }
    if (server == Server.SelfHosted) Field(selfHosted, "Vault URL", keyboard = KeyboardType.Uri)
    Field(email, "Email", keyboard = KeyboardType.Email)
    SecretField(password, "Master password", onDone = submit)
    Problem(status.error)
    Action("Continue", enabled = ready, onClick = submit)
}

private fun hint(method: Method): String = when (method) {
    Method.Authenticator -> "Enter the 6-digit code from your authenticator app."
    Method.Email -> "Enter the code Bitwarden emailed you."
    Method.YubiKey -> "Insert or tap your YubiKey to fill in its code."
    Method.NewDevice -> "Bitwarden emailed you a code to confirm this device."
}

private fun keyboard(method: Method): KeyboardType = if (method == Method.YubiKey) KeyboardType.Password else KeyboardType.Number

@Composable
fun TwoStep(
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
    Header("Two-step login", status.email, leading = { IconAvatar(Icons.Outlined.Shield) })
    Busy(busy)
    if (status.methods.size > 1) Choices(status.methods, method, Method::label) { method = it }
    Note(if (method == Method.Email && emailSent) "Code sent. Check your email." else hint(method))
    Field(code, "Verification code", keyboard = keyboard(method), onDone = submit)
    Problem(status.error)
    Action("Verify & unlock", enabled = ready, onClick = submit)
    Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp), horizontalArrangement = Arrangement.SpaceBetween) {
        TextAction("Cancel", onCancel, enabled = !busy)
        if (method == Method.Email) TextAction(if (emailSent) "Resend code" else "Send email code", onSendEmail, enabled = !busy)
    }
}

@Composable
fun Unlock(
    vault: Vault,
    status: Status,
    busy: Boolean,
    onUnlock: (suspend () -> Status) -> Unit,
    onSignOut: () -> Unit,
) {
    val activity = LocalActivity.current
    val password = rememberTextFieldState()
    val focus = remember { FocusRequester() }
    val ready = !busy && password.text.isNotEmpty()
    val submit = { if (ready) onUnlock { vault.unlock(password.text.toString()) } }
    val biometrics = activity?.takeIf { vault.biometric.enrolled && vault.biometric.available }
    LaunchedEffect(biometrics) { if (biometrics == null) focus.requestFocus() }
    Header("Vault locked", status.email, leading = { IconAvatar(Icons.Outlined.Lock) }) { SignOutMenu(onSignOut) }
    Busy(busy)
    biometrics?.let { owner ->
        Row(Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 4.dp)) {
            Chip("Unlock with biometrics", Emphasis.Primary, onClick = { onUnlock { vault.unlockWithBiometrics(owner, status) } }, Icons.Outlined.Fingerprint)
        }
    }
    SecretField(password, "Master password", Modifier.focusRequester(focus), onDone = submit)
    Problem(status.error)
    Action("Unlock", enabled = ready, onClick = submit)
}
