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
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.Dialog
import app.magpie.browser.theme.Entry
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.Sheet
import app.magpie.browser.theme.SiteEntry
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.Title

private fun bookmarkCount(count: Int): String = if (count == 1) "1 bookmark" else "$count bookmarks"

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
fun BookmarksSheet(browser: Browser, onDismiss: () -> Unit) {
    val favorites = browser.favorites
    val page = browser.tab?.takeUnless { it.blank }
    var currentFolder by remember { mutableStateOf("") }
    var creatingFolder by remember { mutableStateOf(false) }
    var renamingFolder by remember { mutableStateOf<String?>(null) }
    val extraFolders = remember { mutableStateListOf<String>() }
    val openInNewTab = { favorite: Favorite ->
        browser.openInNewTab(favorite.url)
        onDismiss()
    }
    val allFolders = (favorites.folders + extraFolders).distinct().sorted()
    val visibleItems = if (currentFolder.isEmpty()) favorites.inFolder("") else favorites.inFolder(currentFolder)
    Sheet(onDismiss) {
        if (currentFolder.isEmpty()) {
            Title("Bookmarks")
        } else {
            Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                IconAction(Icons.AutoMirrored.Outlined.ArrowBack, "All bookmarks", onClick = { currentFolder = "" })
                Title(currentFolder, Modifier.weight(1f))
            }
        }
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
            Entry(Icons.Outlined.CreateNewFolder, "New folder", onClick = { creatingFolder = true })
        }
        if (favorites.list.isEmpty() && allFolders.isEmpty()) {
            Note("Bookmarks show up here and in Favorites on the tabs sheet.")
        } else if (currentFolder.isNotEmpty() && visibleItems.isEmpty()) {
            Note("No bookmarks in $currentFolder yet.")
        }
        LazyColumn(Modifier.heightIn(max = 480.dp)) {
            if (currentFolder.isEmpty()) {
                items(allFolders, key = { "folder:$it" }) { folder ->
                    Entry(
                        Icons.Outlined.Folder,
                        folder,
                        detail = bookmarkCount(favorites.inFolder(folder).size),
                        onClick = { currentFolder = folder },
                        trailing = {
                            FolderOverflow(
                                folder,
                                onRename = { renamingFolder = folder },
                                onDelete = {
                                    favorites.deleteFolder(folder)
                                    extraFolders.remove(folder)
                                },
                            )
                        },
                    )
                }
            }
            items(visibleItems, key = { it.url }) { favorite ->
                SiteEntry(
                    favorite.url,
                    favorite.title,
                    onClick = {
                        browser.load(favorite.url)
                        onDismiss()
                    },
                    trailing = { Overflow(favorite, favorites, openInNewTab) },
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
                if (name !in extraFolders) extraFolders += name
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
                if (extraFolders.remove(old) && updated !in extraFolders) extraFolders += updated
                if (currentFolder == old) currentFolder = updated
                renamingFolder = null
            },
            onDismiss = { renamingFolder = null },
        )
    }
}
