package app.magpie.browser.password

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.Login
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.AutoAwesome
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.Key
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.MoreHoriz
import androidx.compose.material.icons.outlined.Person
import androidx.compose.material.icons.outlined.Pin
import androidx.compose.material.icons.outlined.Sync
import androidx.compose.material.icons.outlined.Visibility
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.ButtonDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Tab
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Chip
import app.magpie.browser.theme.Emphasis
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.host
import kotlinx.coroutines.launch

private val LIST_MAX_HEIGHT = 420.dp

private sealed interface Screen {
    data object Browse : Screen

    data class Add(val password: String) : Screen

    data object Generator : Screen

    data class Detail(val login: Login) : Screen
}

internal class LoginActions(
    val autofill: Autofill,
    val vault: Vault,
    val fill: ((Login) -> Unit)?,
    val open: (Login) -> Unit,
)

private class Navigation(val open: (Login) -> Unit, val add: () -> Unit, val generator: () -> Unit)

private fun logins(count: Int): String = if (count == 1) "1 login" else "$count logins"

@Composable
private fun MenuEntry(icon: ImageVector, label: String, onClick: () -> Unit) {
    DropdownMenuItem(text = { Text(label) }, leadingIcon = { Icon(icon, contentDescription = null) }, onClick = onClick)
}

@Composable
private fun RowMenu(login: Login, actions: LoginActions) {
    var open by remember { mutableStateOf(false) }
    fun pick(action: () -> Unit) {
        open = false
        action()
    }
    Box {
        IconAction(Icons.Outlined.MoreHoriz, "More for ${login.name}", onClick = { open = true })
        DropdownMenu(open, { open = false }, shape = CARD_SHAPE, containerColor = MaterialTheme.colorScheme.surface, tonalElevation = 0.dp) {
            actions.fill?.let { fill -> MenuEntry(Icons.AutoMirrored.Outlined.Login, "Fill") { pick { fill(login) } } }
            if (login.username.isNotEmpty()) MenuEntry(Icons.Outlined.Person, "Copy username") { pick { actions.autofill.copy("Username", login.username) } }
            if (login.password.isNotEmpty()) MenuEntry(Icons.Outlined.Key, "Copy password") { pick { actions.autofill.copy("Password", login.password) } }
            if (login.totp.isNotEmpty()) MenuEntry(Icons.Outlined.Pin, "Copy TOTP") { pick { actions.autofill.copyCode(login) } }
            HorizontalDivider(thickness = HAIRLINE, color = MaterialTheme.colorScheme.outlineVariant)
            MenuEntry(Icons.Outlined.Visibility, "View & edit") { pick { actions.open(login) } }
        }
    }
}

@Composable
internal fun Initial(name: String) = Avatar {
    Text(name.take(1).uppercase(), fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.bodyMedium)
}

@Composable
private fun LoginRow(login: Login, tap: Tap, actions: LoginActions) {
    val fill = actions.fill?.takeIf { tap == Tap.Fill }
    Row(
        Modifier.fillMaxWidth()
            .clickable { fill?.invoke(login) ?: actions.open(login) }
            .padding(start = GUTTER, end = 8.dp, top = 8.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Initial(login.name)
        Column(Modifier.weight(1f)) {
            Text(login.name, maxLines = 1, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.bodyLarge)
            Text(
                login.username.ifEmpty { host(login.uri) },
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        if (login.totp.isNotEmpty()) TotpPill(actions.vault, login) { actions.autofill.copyCode(login) }
        RowMenu(login, actions)
    }
}

@Composable
private fun SectionHead(title: String, count: Int) {
    Row(Modifier.fillMaxWidth().padding(start = GUTTER, end = GUTTER, top = 14.dp, bottom = 4.dp)) {
        listOf(title.uppercase(), count.toString()).forEachIndexed { index, text ->
            Text(
                text,
                modifier = if (index == 0) Modifier.weight(1f) else Modifier,
                fontSize = 11.5.sp,
                fontWeight = FontWeight.SemiBold,
                letterSpacing = 0.8.sp,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

private fun LazyListScope.section(section: Section, actions: LoginActions) {
    item(key = section.title) { SectionHead(section.title, section.logins.size) }
    items(section.logins, key = { "${section.title}/${it.id}" }) { LoginRow(it, section.tap, actions) }
}

@Composable
private fun FooterLink(icon: ImageVector, label: String, onClick: () -> Unit) {
    TextButton(onClick = onClick, shape = CONTROL_SHAPE, colors = ButtonDefaults.textButtonColors(contentColor = MaterialTheme.colorScheme.onSurfaceVariant)) {
        Icon(icon, contentDescription = null, modifier = Modifier.size(18.dp))
        Text(label, modifier = Modifier.padding(start = 6.dp))
    }
}

@Composable
private fun Footer(navigation: Navigation) {
    HorizontalDivider(thickness = HAIRLINE, color = MaterialTheme.colorScheme.outlineVariant)
    Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 4.dp), horizontalArrangement = Arrangement.SpaceBetween) {
        FooterLink(Icons.Outlined.Add, "Add login", navigation.add)
        FooterLink(Icons.Outlined.AutoAwesome, "Generator", navigation.generator)
    }
}

@Composable
private fun Logins(
    browser: Browser,
    page: Tab?,
    status: Status,
    opening: Opening,
    navigation: Navigation,
    vaultActions: VaultActions,
) {
    val vault = browser.vault
    val scope = rememberCoroutineScope()
    val search = rememberTextFieldState()
    val focus = remember { FocusRequester() }
    val query = search.text.trim().toString()
    var matches by remember { mutableStateOf(emptyList<Login>()) }
    var results by remember { mutableStateOf(emptyList<Login>()) }
    var revision by remember { mutableIntStateOf(0) }
    var syncing by remember { mutableStateOf(false) }
    val site = page?.let { host(it.url) }
    val actions = LoginActions(browser.autofill, vault, vaultActions.fill, navigation.open)
    LaunchedEffect(page?.url, revision) { matches = page?.let { vault.matches(it.url) }.orEmpty() }
    LaunchedEffect(query, revision) { results = vault.search(query) }
    LaunchedEffect(opening) { if (opening == Opening.Search) focus.requestFocus() }
    fun sync() = scope.launch {
        syncing = true
        val reply = vault.sync()
        syncing = false
        revision++
        browser.toast.show(reply.error.ifEmpty { "Vault synced · ${logins(vault.search("").size)}" })
    }

    Header(site ?: "Passwords", status.email, leading = { IconAvatar(Icons.Outlined.Key) }) {
        IconAction(Icons.Outlined.Sync, "Sync vault", onClick = { sync() })
        IconAction(Icons.Outlined.Lock, "Lock vault", onClick = vaultActions.lock)
        SignOutMenu(vaultActions.signOut)
    }
    Busy(syncing)
    Field(search, "Search vault", Modifier.focusRequester(focus))
    val sections = sections(Listing(site, matches, results, query))
    LazyColumn(Modifier.heightIn(max = LIST_MAX_HEIGHT)) {
        sections.forEach { section(it, actions) }
        if (sections.isEmpty() && query.isNotEmpty()) {
            item(key = "empty") {
                Note("No logins match \"$query\".")
                Row(Modifier.padding(horizontal = GUTTER)) { Chip("Add login", Emphasis.Plain, navigation.add, Icons.Outlined.Add) }
            }
        }
    }
    Footer(navigation)
}

internal class VaultActions(val fill: ((Login) -> Unit)?, val lock: () -> Unit, val signOut: () -> Unit)

@Composable
fun Unlocked(
    browser: Browser,
    page: Tab?,
    status: Status,
    opening: Opening,
    onFilled: () -> Unit,
    onLock: () -> Unit,
    onSignOut: () -> Unit,
) {
    var screen by remember { mutableStateOf(if (opening == Opening.Add) Screen.Add("") else Screen.Browse) }
    val browse = { screen = Screen.Browse }
    BackHandler(enabled = screen != Screen.Browse, onBack = browse)
    val fill = page?.let { tab ->
        { login: Login ->
            browser.autofill.fill(tab, login)
            onFilled()
        }
    }
    fun saved(login: NewLogin) {
        if (page == null) return browse()
        page.fill(login.username, login.password)
        onFilled()
    }
    val navigation = Navigation(open = { screen = Screen.Detail(it) }, add = { screen = Screen.Add("") }, generator = { screen = Screen.Generator })
    when (val current = screen) {
        Screen.Browse -> Logins(browser, page, status, opening, navigation, VaultActions(fill, onLock, onSignOut))
        is Screen.Add -> AddLogin(browser, page, current.password, onBack = browse, onSaved = ::saved)
        Screen.Generator -> GeneratorPanel(browser, onBack = browse, onUse = { screen = Screen.Add(it) })
        is Screen.Detail -> LoginDetail(browser, current.login, fill, onBack = browse)
    }
}
