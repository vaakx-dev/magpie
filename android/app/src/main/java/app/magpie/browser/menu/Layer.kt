package app.magpie.browser.menu

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Bookmarks
import androidx.compose.material.icons.outlined.ManageHistory
import androidx.compose.material.icons.outlined.Star
import androidx.compose.material.icons.outlined.StarBorder
import androidx.compose.runtime.Composable
import app.magpie.browser.browser.Panel

enum class Layer { Root, History, Bookmarks }

private const val RECENT_HISTORY_COUNT = 15

@Composable
fun HistoryLayer(menu: Menu) {
    val recent = menu.browser.history.visits.take(RECENT_HISTORY_COUNT)
    Header("History", onBack = { menu.enter(Layer.Root) })
    if (recent.isNotEmpty()) {
        Heading("Recent History")
        ScrollList { recent.forEach { Link(it.url, it.title, onOpen = { menu.load(it.url) }) } }
        Divider()
    }
    Item(Icons.Outlined.ManageHistory, "Manage History", onClick = { menu.show(Panel.History) })
}

@Composable
private fun BookmarkPage(menu: Menu) {
    val page = menu.page ?: return
    val favorites = menu.browser.favorites
    val saved = favorites.contains(page.url)
    Item(
        if (saved) Icons.Outlined.Star else Icons.Outlined.StarBorder,
        if (saved) "Remove Bookmark" else "Bookmark This Page",
        onClick = { favorites.toggle(page.url, page.title) },
    )
    Divider()
}

@Composable
fun BookmarksLayer(menu: Menu) {
    val favorites = menu.browser.favorites.list
    Header("Bookmarks", onBack = { menu.enter(Layer.Root) })
    BookmarkPage(menu)
    if (favorites.isNotEmpty()) {
        Heading("Favorites")
        ScrollList { favorites.forEach { Link(it.url, it.title, onOpen = { menu.load(it.url) }) } }
        Divider()
    }
    Item(Icons.Outlined.Bookmarks, "Manage Bookmarks", onClick = { menu.show(Panel.Bookmarks) })
}
