package app.magpie.browser.favorite

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.outlined.CreateNewFolder
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.outlined.MoreVert
import androidx.compose.material.icons.outlined.Star
import androidx.compose.material.icons.outlined.StarBorder
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.space.ordinary
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.Dialog
import app.magpie.browser.theme.Entry
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.MenuPanel
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.SearchBox
import app.magpie.browser.theme.SiteEntry
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.Title

private fun bookmarkCount(count: Int): String = if (count == 1) "1 bookmark" else "$count bookmarks"

private fun Favorite.matches(query: String): Boolean =
    title.contains(query, ignoreCase = true) || url.contains(query, ignoreCase = true)

@Composable
private fun Overflow(favorite: Favorite, favorites: Favorites, onOpenInNewTab: (Favorite) -> Unit) {
    var menu by remember { mutableStateOf(false) }
    Box {
        IconAction(Icons.Outlined.MoreVert, "Bookmark options", onClick = { menu = true })
        FavoriteMenu(favorite, favorites, menu, onOpenInNewTab, onDismiss = { menu = false })
    }
}

@Composable
private fun FolderOverflow(
    folder: String,
    onRename: () -> Unit,
    onDelete: () -> Unit,
) {
    var menu by remember { mutableStateOf(false) }
    Box {
        IconAction(Icons.Outlined.MoreVert, "Folder options", onClick = { menu = true })
        DropdownMenu(
            expanded = menu,
            onDismissRequest = { menu = false },
            shape = CARD_SHAPE,
            containerColor = MaterialTheme.colorScheme.surface,
            tonalElevation = 0.dp,
        ) {
            DropdownMenuItem(
                text = { Text("Rename folder") },
                onClick = {
                    menu = false
                    onRename()
                },
            )
            DropdownMenuItem(
                text = { Text("Delete folder") },
                onClick = {
                    menu = false
                    onDelete()
                },
            )
        }
    }
}

@Composable
private fun FolderNameDialog(
    title: String,
    initial: String,
    confirmLabel: String,
    onConfirm: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val name = rememberTextFieldState(initial)
    val clean = name.text.trim().toString()
    val submit = { if (clean.isNotEmpty()) onConfirm(clean) }
    Dialog(
        title,
        onDismiss,
        confirm = { SolidButton(confirmLabel, onClick = submit, enabled = clean.isNotEmpty()) },
        cancel = { TextAction("Cancel", onDismiss) },
    ) {
        Field(name, "Folder name", onDone = submit)
    }
}

@Composable
private fun LibraryTitle(savedOnly: Boolean, folder: String, back: () -> Unit) {
    if (folder.isEmpty()) {
        Title(if (savedOnly) "Saved · Play Later" else "Bookmarks")
        return
    }
    Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        IconAction(Icons.AutoMirrored.Outlined.ArrowBack, "All bookmarks", onClick = back)
        Title(folder, Modifier.weight(1f))
    }
}

@Composable
private fun BookmarkActions(browser: Browser, currentFolder: String, newFolder: () -> Unit) {
    val favorites = browser.favorites
    val page = browser.tab?.takeIf { it.space.ordinary && !it.blank }
    page?.let {
        val saved = favorites.contains(it.url)
        val label = when {
            saved -> "Remove this page"
            currentFolder.isNotEmpty() -> "Bookmark in $currentFolder"
            else -> "Bookmark this page"
        }
        Entry(
            if (saved) Icons.Outlined.Star else Icons.Outlined.StarBorder,
            label,
            detail = it.label,
            onClick = { favorites.toggle(it.url, it.title, currentFolder) },
        )
    }
    if (currentFolder.isEmpty()) {
        Entry(Icons.Outlined.CreateNewFolder, "New folder", onClick = newFolder)
    }
}

@Composable
fun BookmarksSheet(browser: Browser, onDismiss: () -> Unit, savedOnly: Boolean = false) {
    val favorites = browser.favorites
    var currentFolder by remember { mutableStateOf("") }
    var query by rememberSaveable { mutableStateOf("") }
    var creatingFolder by remember { mutableStateOf(false) }
    var renamingFolder by remember { mutableStateOf<String?>(null) }
    val openInNewTab = { favorite: Favorite ->
        browser.openInNewTab(favorite.url)
        onDismiss()
    }
    val typed = query.trim()
    val allFolders = favorites.folders
    val visibleFolders = when {
        savedOnly || currentFolder.isNotEmpty() -> emptyList()
        typed.isEmpty() -> allFolders
        else -> allFolders.filter { it.contains(typed, ignoreCase = true) }
    }
    val visibleItems = when {
        savedOnly -> favorites.list.filter { it.later && it.matches(typed) }
        typed.isEmpty() -> favorites.inFolder(currentFolder)
        currentFolder.isEmpty() -> favorites.list.filter { it.matches(typed) }
        else -> favorites.inFolder(currentFolder).filter { it.matches(typed) }
    }
    val settings = browser.settings
    MenuPanel(settings.menuStyle, settings.menuSide, settings.menuEdge, onDismiss) {
        LibraryTitle(savedOnly, currentFolder) {
            currentFolder = ""
            query = ""
        }
        if (favorites.list.isNotEmpty() || allFolders.isNotEmpty()) {
            SearchBox(
                query,
                "Search bookmarks",
                { query = it },
                Modifier.padding(start = GUTTER, end = GUTTER, top = 4.dp, bottom = 4.dp),
                containerColor = MaterialTheme.colorScheme.surfaceVariant,
            )
        }
        if (!savedOnly && typed.isEmpty()) BookmarkActions(browser, currentFolder) { creatingFolder = true }
        when {
            savedOnly && visibleItems.isEmpty() -> Note("No saved pages here.")
            favorites.list.isEmpty() && allFolders.isEmpty() ->
                Note("Bookmarks show up here, on the new tab screen, and in the address bar.")
            typed.isNotEmpty() && visibleFolders.isEmpty() && visibleItems.isEmpty() ->
                Note("No bookmarks match “$typed”.")
            currentFolder.isNotEmpty() && visibleItems.isEmpty() ->
                Note("No bookmarks in $currentFolder yet.")
        }
        LazyColumn(Modifier.heightIn(max = 480.dp)) {
            items(visibleFolders, key = { "folder:$it" }) { folder ->
                Entry(
                    Icons.Outlined.Folder,
                    folder,
                    detail = bookmarkCount(favorites.inFolder(folder).size),
                    onClick = {
                        currentFolder = folder
                        query = ""
                    },
                    trailing = {
                        FolderOverflow(
                            folder,
                            onRename = { renamingFolder = folder },
                            onDelete = { favorites.deleteFolder(folder) },
                        )
                    },
                )
            }
            items(visibleItems, key = { it.url }) { favorite ->
                SiteEntry(
                    favorite.url,
                    favorite.title,
                    onClick = {
                        browser.load(favorite.url)
                        onDismiss()
                    },
                    trailing = {
                        if (savedOnly) {
                            IconAction(Icons.Outlined.Star, "Remove from Play Later", onClick = {
                                favorites.replace(favorite, favorite.copy(later = false))
                            })
                        } else Overflow(favorite, favorites, openInNewTab)
                    },
                )
            }
        }
    }
    if (creatingFolder) {
        FolderNameDialog(
            "New folder",
            "",
            "Create",
            onConfirm = { name ->
                favorites.createFolder(name)
                currentFolder = name
                creatingFolder = false
            },
            onDismiss = { creatingFolder = false },
        )
    }
    renamingFolder?.let { old ->
        FolderNameDialog(
            "Rename folder",
            old,
            "Rename",
            onConfirm = { updated ->
                favorites.renameFolder(old, updated)
                if (currentFolder == old) currentFolder = updated
                renamingFolder = null
            },
            onDismiss = { renamingFolder = null },
        )
    }
}
