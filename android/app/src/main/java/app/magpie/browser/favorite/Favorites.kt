package app.magpie.browser.favorite

import android.content.SharedPreferences
import androidx.compose.runtime.mutableStateListOf
import androidx.core.content.edit
import org.json.JSONArray
import org.json.JSONObject

enum class Destination(val label: String) { Home("Favorites"), Bookmark("Bookmarks"), Later("Play Later") }

data class Favorite(
    val url: String,
    val title: String,
    val folder: String = "",
    val home: Boolean = true,
    val later: Boolean = false,
)

private const val FAVORITES = "favorites"
private const val FOLDERS = "favorite_folders"
private val DEFAULTS = listOf(
    Favorite("https://www.youtube.com", "YouTube"),
    Favorite("https://github.com/vaakx-dev/magpie", "Magpie"),
)

fun Favorite.json(): JSONObject = JSONObject().put("url", url).put("title", title).apply {
    if (!home) put("home", false)
    if (later) put("later", true)
    if (folder.isNotEmpty()) put("folder", folder)
}

fun favorites(array: JSONArray): List<Favorite> =
    (0 until array.length()).map { array.getJSONObject(it) }.map {
        Favorite(it.getString("url"), it.getString("title"), it.optString("folder", ""), it.optBoolean("home", true), it.optBoolean("later"))
    }

fun stored(json: String?): List<Favorite> = json?.let { favorites(JSONArray(it)) } ?: DEFAULTS

fun storedFolders(json: String?): List<String> {
    if (json.isNullOrBlank()) return emptyList()
    val array = JSONArray(json)
    return (0 until array.length()).map { array.getString(it).trim() }.filter(String::isNotBlank).distinct()
}

class Favorites(private val preferences: SharedPreferences) {
    val list = mutableStateListOf<Favorite>().apply { addAll(stored(preferences.getString(FAVORITES, null))) }
    private val savedFolders = mutableStateListOf<String>().apply { addAll(storedFolders(preferences.getString(FOLDERS, null))) }

    val folders: List<String>
        get() = (list.map(Favorite::folder) + savedFolders).filter(String::isNotBlank).distinct().sorted()

    fun inFolder(folder: String): List<Favorite> = list.filter { it.folder == folder }

    fun contains(url: String): Boolean = list.any { it.url == url }

    fun createFolder(name: String) {
        val clean = name.trim()
        if (clean.isBlank() || clean in savedFolders) return
        savedFolders += clean
        save()
    }

    fun add(url: String, title: String, destination: Destination) {
        val existing = list.find { it.url == url }
        val item = existing ?: Favorite(url, title.ifBlank { url }, home = false)
        val updated = when (destination) {
            Destination.Home -> item.copy(home = true)
            Destination.Later -> item.copy(later = true)
            Destination.Bookmark -> item
        }
        if (existing == null) list += updated else list[list.indexOf(existing)] = updated
        save()
    }

    fun toggle(url: String, title: String, folder: String = ""): (() -> Unit)? {
        val existing = list.find { it.url == url }
        if (existing == null) {
            list += Favorite(url, title.ifBlank { url }, folder.trim())
            save()
            return null
        }
        val index = list.indexOf(existing)
        remove(existing)
        return {
            if (!contains(url)) {
                list.add(index.coerceAtMost(list.size), existing)
                save()
            }
        }
    }

    fun renameFolder(from: String, to: String) {
        val clean = to.trim()
        if (from.isBlank() || clean.isBlank() || from == clean) return
        list.indices.forEach { index ->
            val item = list[index]
            if (item.folder == from) list[index] = item.copy(folder = clean)
        }
        if (savedFolders.remove(from) && clean !in savedFolders) savedFolders += clean
        save()
    }

    fun deleteFolder(folder: String) {
        if (folder.isBlank()) return
        list.indices.forEach { index ->
            val item = list[index]
            if (item.folder == folder) list[index] = item.copy(folder = "")
        }
        savedFolders.remove(folder)
        save()
    }

    fun remove(favorite: Favorite) {
        list -= favorite
        save()
    }

    fun addShortcut(shortcut: Favorite) {
        val existing = list.indexOfFirst { it.url == shortcut.url }
        if (existing < 0) list += shortcut else list[existing] = list[existing].copy(title = shortcut.title, home = true)
        save()
    }

    fun replace(favorite: Favorite, edited: Favorite) {
        list.removeAll { it.url == edited.url && it != favorite }
        list[list.indexOf(favorite)] = edited
        save()
    }

    fun restore(favorites: List<Favorite>) {
        list.clear()
        list.addAll(favorites.distinctBy(Favorite::url))
        savedFolders.clear()
        save()
    }

    private fun save() {
        val array = JSONArray(list.map { it.json() })
        val folderArray = JSONArray(savedFolders.distinct().sorted())
        preferences.edit {
            putString(FAVORITES, array.toString())
            putString(FOLDERS, folderArray.toString())
        }
    }
}
