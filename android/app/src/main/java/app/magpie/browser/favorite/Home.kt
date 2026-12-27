package app.magpie.browser.favorite

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Bookmarks
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.outlined.Link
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
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.magpie.browser.favicon.SiteMark
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Panel
import app.magpie.browser.favicon.Favicon
import app.magpie.browser.settings.HomeAction
import app.magpie.browser.settings.Settings
import app.magpie.browser.settings.SwitchItem
import app.magpie.browser.space.Space
import app.magpie.browser.space.ordinary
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
internal fun EditHome(settings: Settings, close: () -> Unit) {
    Dialog("Edit home", close, confirm = { TextAction("Done", close) }) {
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
        Tile("Add shortcut", add = true, open = { menu = true }) { Icon(Icons.Outlined.Add, null, Modifier.size(22.dp)) }
        DropdownMenu(menu, onDismissRequest = { menu = false }) {
            DropdownMenuItem(text = { Text("Custom URL") }, leadingIcon = { Icon(Icons.Outlined.Link, null) }, onClick = { menu = false; editing = true })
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

internal sealed interface HomeTile {
    data class Site(val favorite: Favorite) : HomeTile
    data class Action(val action: HomeAction) : HomeTile
    data object Add : HomeTile
}

private const val COLUMNS = 4
private val GAP = 12.dp
private val SHAPE = RoundedCornerShape(12.dp)

internal fun homeRows(space: Space, settings: Settings, favorites: Favorites): List<List<HomeTile>> {
    if (!space.ordinary || !settings.homeFavorites) return emptyList()
    return buildList {
        favorites.list.forEach { if (it.home) add(HomeTile.Site(it)) }
        HomeAction.entries.forEach { if (it in settings.homeActions) add(HomeTile.Action(it)) }
        add(HomeTile.Add)
    }.chunked(COLUMNS)
}

@Composable
private fun Tile(
    label: String,
    add: Boolean = false,
    open: () -> Unit,
    hold: (() -> Unit)? = null,
    content: @Composable () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Box(
        Modifier.sizeIn(maxWidth = 72.dp).aspectRatio(1f).clip(SHAPE)
            .background(if (add) colors.surfaceVariant else colors.surface)
            .semantics(mergeDescendants = true) { contentDescription = label }
            .combinedClickable(onLongClickLabel = if (hold != null) "Shortcut options" else null, onLongClick = hold, onClick = open),
        contentAlignment = Alignment.Center,
    ) { content() }
}

@Composable
private fun SiteTile(favorite: Favorite, browser: Browser) {
    var menu by remember(favorite.url) { mutableStateOf(false) }
    Tile(favorite.title, open = { browser.navigate(favorite.url) }, hold = { menu = true }) {
        SiteMark(favorite.url)
    }
    FavoriteMenu(favorite, browser.favorites, menu, { browser.openInNewTab(it.url) }, onDismiss = { menu = false })
}

@Composable
private fun ActionTile(action: HomeAction, browser: Browser, onOpen: (Panel) -> Unit) {
    var menu by remember(action) { mutableStateOf(false) }
    val open = {
        when (action) {
            HomeAction.History -> onOpen(Panel.History)
            HomeAction.Downloads -> onOpen(Panel.Downloads)
            HomeAction.Bookmarks -> onOpen(Panel.Bookmarks)
            HomeAction.PrivateTab -> browser.openPrivate()
        }
        Unit
    }
    Tile(action.label, open = open, hold = { menu = true }) { Icon(action.icon, null, Modifier.size(22.dp)) }
    DropdownMenu(menu, onDismissRequest = { menu = false }) {
        DropdownMenuItem(text = { Text("Remove ${action.label}") }, onClick = {
            menu = false
            browser.settings.homeActions -= action
        })
    }
}

@Composable
private fun HomeRow(row: List<HomeTile>, browser: Browser, onOpen: (Panel) -> Unit) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(GAP)) {
        repeat(COLUMNS) { column ->
            Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
                when (val tile = row.getOrNull(column)) {
                    is HomeTile.Site -> SiteTile(tile.favorite, browser)
                    is HomeTile.Action -> ActionTile(tile.action, browser, onOpen)
                    HomeTile.Add -> AddShortcut(browser.favorites, browser.settings)
                    null -> Unit
                }
            }
        }
    }
}

@Composable
fun Home(browser: Browser, modifier: Modifier, onOpen: (Panel) -> Unit) {
    val settings = browser.settings
    Box(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).then(modifier), contentAlignment = Alignment.BottomCenter) {
        if (!browser.space.ordinary || settings.blankHome) return@Box
        val rows = homeRows(browser.space, settings, browser.favorites)
        val visits = if (settings.homeRecent) browser.history.visits.take(3) else emptyList()
        LazyColumn(
            Modifier.padding(horizontal = 24.dp).widthIn(max = 336.dp).fillMaxWidth().fillMaxHeight(0.55f),
            reverseLayout = true,
            verticalArrangement = Arrangement.spacedBy(GAP, Alignment.Bottom),
        ) {
            items(rows.asReversed()) { row -> HomeRow(row, browser, onOpen) }
            items(visits.asReversed()) { visit ->
                Row(
                    Modifier.fillMaxWidth().clickable { browser.load(visit.url) }.heightIn(min = 48.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(GAP),
                ) {
                    Favicon(visit.url, 28.dp)
                    Text(visit.title.ifBlank { bare(visit.url) }, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }
}
