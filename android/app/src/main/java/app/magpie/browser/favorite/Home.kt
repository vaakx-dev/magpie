package app.magpie.browser.favorite

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Bookmarks
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Panel
import app.magpie.browser.favicon.Favicon
import app.magpie.browser.settings.HomeAction
import app.magpie.browser.settings.PickItem
import app.magpie.browser.settings.Settings
import app.magpie.browser.settings.SwitchItem
import app.magpie.browser.space.Profile
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.Dialog
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.bare

private val HomeAction.icon get() = when (this) {
    HomeAction.History -> Icons.Outlined.History
    HomeAction.Downloads -> Icons.Outlined.Download
    HomeAction.Bookmarks -> Icons.Outlined.Bookmarks
    HomeAction.PrivateTab -> Icons.Outlined.VisibilityOff
}

@Composable
private fun EditHome(settings: Settings, close: () -> Unit) {
    Dialog("Edit home", close, confirm = { TextAction("Done", close) }) {
        PickItem("Blank", settings.blankHome, settings::useBlankHome)
        SwitchItem(null, "Favorites", settings.homeFavorites, { settings.homeFavorites = it })
        SwitchItem(null, "Recent", settings.homeRecent, { settings.homeRecent = it })
        settings.homeActions.forEach { action ->
            TextAction("Remove ${action.label}", { settings.homeActions -= action })
        }
    }
}

@Composable
private fun AddShortcut(favorites: Favorites, settings: Settings) {
    var menu by remember { mutableStateOf(false) }
    var editing by remember { mutableStateOf(false) }
    Box {
        ShortcutTile(null) { menu = true }
        DropdownMenu(menu, onDismissRequest = { menu = false }) {
            DropdownMenuItem(text = { Text("Custom URL") }, onClick = { menu = false; editing = true })
            HomeAction.entries.filterNot { it in settings.homeActions }.forEach { action ->
                DropdownMenuItem(
                    text = { Text(action.label) },
                    leadingIcon = { Icon(action.icon, null) },
                    onClick = { settings.homeActions += action; menu = false },
                )
            }
        }
    }
    if (!editing) return
    val title = rememberTextFieldState()
    val url = rememberTextFieldState()
    val favorite = shortcut(title.text.toString(), url.text.toString())
    val close = { editing = false }
    val save = {
        if (favorite != null) {
            favorites.addShortcut(favorite)
            close()
        }
    }
    Dialog("Add shortcut", close, confirm = { SolidButton("Add", save, enabled = favorite != null) }, cancel = { TextAction("Cancel", close) }) {
        Field(url, "URL", keyboard = KeyboardType.Uri, onDone = save)
        Field(title, "Title (optional)", onDone = save)
    }
}

@Composable
private fun ShortcutTile(action: HomeAction?, open: () -> Unit) {
    Column(
        Modifier.width(TILE_WIDTH).clip(CARD_SHAPE).clickable(onClick = open).padding(vertical = 4.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Box(Modifier.size(48.dp).background(MaterialTheme.colorScheme.surfaceVariant, CARD_SHAPE), contentAlignment = Alignment.Center) {
            Icon(action?.icon ?: Icons.Outlined.Add, null)
        }
        Text(action?.label ?: "Add", fontSize = 11.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun Recent(browser: Browser) {
    val visits = browser.history.visits.take(3)
    if (visits.isEmpty()) return
    Text("Recent", Modifier.padding(horizontal = 20.dp), style = MaterialTheme.typography.labelLarge)
    visits.forEach { visit ->
        Row(
            Modifier.fillMaxWidth().clickable { browser.load(visit.url) }.padding(horizontal = 20.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Favicon(visit.url, 28.dp)
            Text(visit.title.ifBlank { bare(visit.url) }, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

@Composable
fun Home(browser: Browser, modifier: Modifier, onOpen: (Panel) -> Unit) {
    val settings = browser.settings
    var editing by remember { mutableStateOf(false) }
    Column(
        modifier.fillMaxSize().background(MaterialTheme.colorScheme.background),
        verticalArrangement = Arrangement.Bottom,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState())) {
            if (settings.homeRecent && browser.space.profile != Profile.Private) Recent(browser)
            if (settings.homeFavorites) {
                val actions = HomeAction.entries.filter { it in settings.homeActions }
                Grid(browser.favorites, { browser.navigate(it.url) }, { browser.openInNewTab(it.url) }, actions.size + 1) { index ->
                    val action = actions.getOrNull(index)
                    if (action == null) AddShortcut(browser.favorites, settings)
                    else ShortcutTile(action) {
                        when (action) {
                            HomeAction.History -> onOpen(Panel.History)
                            HomeAction.Downloads -> onOpen(Panel.Downloads)
                            HomeAction.Bookmarks -> onOpen(Panel.Bookmarks)
                            HomeAction.PrivateTab -> browser.openPrivate()
                        }
                    }
                }
            }
        }
        TextAction("Edit home", { editing = true })
    }
    if (editing) EditHome(settings) { editing = false }
}
