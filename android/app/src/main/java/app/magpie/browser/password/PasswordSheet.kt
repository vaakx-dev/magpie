package app.magpie.browser.password

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.Logout
import androidx.compose.material.icons.outlined.MoreHoriz
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.settings.MenuStyle
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Confirmation
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.LocalUiTokens
import app.magpie.browser.theme.MenuPanel
import app.magpie.browser.theme.Note
import kotlinx.coroutines.launch

enum class Opening { Browse, Search, Add }

private val AVATAR_SIZE = 36.dp
private const val AVATAR_TINT = 0.1f

@Composable
internal fun Avatar(content: @Composable () -> Unit) {
    Box(
        Modifier.size(AVATAR_SIZE).clip(CONTROL_SHAPE).background(MaterialTheme.colorScheme.onSurface.copy(alpha = AVATAR_TINT)),
        contentAlignment = Alignment.Center,
        content = { content() },
    )
}

@Composable
internal fun IconAvatar(icon: ImageVector) = Avatar { Icon(icon, contentDescription = null, modifier = Modifier.size(18.dp)) }

@Composable
internal fun Header(
    title: String,
    subtitle: String,
    leading: @Composable () -> Unit,
    actions: @Composable RowScope.() -> Unit = {},
) {
    Row(
        Modifier.fillMaxWidth().padding(start = GUTTER, end = 8.dp, top = 4.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        leading()
        Column(Modifier.weight(1f)) {
            Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
            if (subtitle.isNotEmpty()) {
                Text(subtitle, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        actions()
    }
}

@Composable
internal fun SignOutMenu(onSignOut: () -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box {
        IconAction(Icons.Outlined.MoreHoriz, "Vault options", onClick = { open = true })
        DropdownMenu(open, { open = false }, shape = CARD_SHAPE, containerColor = MaterialTheme.colorScheme.surface, tonalElevation = 0.dp) {
            DropdownMenuItem(
                text = { Text("Sign out…") },
                leadingIcon = { Icon(Icons.AutoMirrored.Outlined.Logout, contentDescription = null) },
                onClick = {
                    open = false
                    onSignOut()
                },
            )
        }
    }
}

@Composable
internal fun Busy(busy: Boolean) {
    if (!busy) return
    LinearProgressIndicator(
        color = MaterialTheme.colorScheme.onSurface,
        trackColor = Color.Transparent,
        modifier = Modifier.fillMaxWidth().padding(horizontal = GUTTER),
    )
}

@Composable
internal fun Problem(error: String) {
    if (error.isNotEmpty()) Note(error)
}

@Composable
internal fun Action(label: String, enabled: Boolean, onClick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Button(
        onClick = onClick,
        modifier = Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 8.dp),
        enabled = enabled,
        shape = CONTROL_SHAPE,
        colors = ButtonDefaults.buttonColors(
            containerColor = colors.onSurface,
            contentColor = tokens.onInk,
            disabledContainerColor = colors.surfaceVariant,
            disabledContentColor = colors.onSurfaceVariant,
        ),
        elevation = null,
    ) { Text(label) }
}

@Composable
fun PasswordSheet(browser: Browser, opening: Opening, onDismiss: () -> Unit, style: MenuStyle = browser.settings.menuStyle) {
    val vault = browser.vault
    val settings = browser.settings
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

    MenuPanel(style, settings.menuSide, settings.addressBar, onDismiss) {
        val current = status
        if (current == null) return@MenuPanel Busy(busy = true)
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
                vault,
                current,
                busy,
                onUnlock = { unlock -> run(unlock) },
                onSignOut = { signingOut = true },
            )
            Lock.Unlocked -> Unlocked(
                browser,
                browser.tab?.takeUnless { it.blank },
                current,
                opening,
                onFilled = onDismiss,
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
