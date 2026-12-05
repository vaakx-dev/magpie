package app.magpie.browser.password

import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.AutoAwesome
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.Key
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Tab
import app.magpie.browser.theme.Chip
import app.magpie.browser.theme.Emphasis
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.IconAction

@Composable
private fun Chips(browser: Browser, tab: Tab, suggestions: Suggestions, onOpen: (Opening) -> Unit) {
    when (suggestions) {
        Suggestions.Hidden -> Unit
        Suggestions.Unlock -> Chip("Unlock Bitwarden", Emphasis.Primary, { onOpen(Opening.Browse) }, Icons.Outlined.Lock)
        is Suggestions.Logins -> {
            suggestions.logins.forEach { login ->
                Chip(login.username.ifEmpty { login.name }, Emphasis.Primary, { browser.autofill.fill(tab, login) }, Icons.Outlined.Key)
            }
            Chip("Search", Emphasis.Plain, { onOpen(Opening.Search) }, Icons.Outlined.Search)
            Chip("Generate", Emphasis.Plain, { browser.autofill.fillNewPassword(tab) }, Icons.Outlined.AutoAwesome)
            Chip("New login", Emphasis.Plain, { onOpen(Opening.Add) }, Icons.Outlined.Add)
        }
    }
}

@Composable
fun LoginStrip(browser: Browser, tab: Tab, onOpen: (Opening) -> Unit, modifier: Modifier = Modifier) {
    if (!tab.loginField || browser.settings.passwordService != Service.BuiltIn) return
    val vault = browser.vault
    var shown by remember { mutableStateOf<Suggestions>(Suggestions.Hidden) }
    LaunchedEffect(tab.url) {
        val lock = vault.status().lock
        shown = suggestions(lock, if (lock == Lock.Unlocked) vault.matches(tab.url) else emptyList())
    }
    if (shown == Suggestions.Hidden) return
    val colors = MaterialTheme.colorScheme
    Column(modifier.fillMaxWidth().background(colors.background)) {
        HorizontalDivider(thickness = HAIRLINE, color = colors.outlineVariant)
        Row(Modifier.fillMaxWidth().padding(start = 10.dp, top = 8.dp, bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            Row(
                Modifier.weight(1f).horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) { Chips(browser, tab, shown, onOpen) }
            IconAction(Icons.Outlined.Close, "Hide password suggestions", onClick = tab::leaveLoginField)
        }
    }
}
