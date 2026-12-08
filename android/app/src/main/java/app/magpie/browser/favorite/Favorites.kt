package app.magpie.browser.favorite

import android.content.SharedPreferences
import androidx.compose.runtime.mutableStateListOf
import androidx.core.content.edit
import org.json.JSONArray
import org.json.JSONObject

data class Favorite(val url: String, val title: String, val folder: String = "")

private const val FAVORITES = "favorites"
private val DEFAULTS = listOf(
    Favorite("https://www.youtube.com", "YouTube"),
    Favorite("https://github.com/vaakx-dev/magpie", "Magpie"),
)

fun Favorite.json(): JSONObject = JSONObject().put("url", url).put("title", title).apply {
    if (folder.isNotEmpty()) put("folder", folder)
}

fun favorites(array: JSONArray): List<Favorite> =
    (0 until array.length()).map { array.getJSONObject(it) }.map {
        Favorite(it.getString("url"), it.getString("title"), it.optString("folder", ""))
    }

fun stored(json: String?): List<Favorite> = json?.let { favorites(JSONArray(it)) } ?: DEFAULTS

class Favorites(private val preferences: SharedPreferences) {
    val list = mutableStateListOf<Favorite>().apply { addAll(stored(preferences.getString(FAVORITES, null))) }

    val folders: List<String>
        get() = list.map(Favorite::folder).filter(String::isNotBlank).distinct().sorted()

    fun inFolder(folder: String): List<Favorite> = list.filter { it.folder == folder }

    fun contains(url: String): Boolean = list.any { it.url == url }

    fun toggle(url: String, title: String, folder: String = "") {
        val existing = list.find { it.url == url }
        if (existing == null) list += Favorite(url, title.ifBlank { url }, folder.trim()) else list -= existing
        save()
    }

    fun renameFolder(from: String, to: String) {
        val clean = to.trim()
        if (from.isBlank() || clean.isBlank() || from == clean) return
        list.indices.forEach { index ->
            val item = list[index]
            if (item.folder == from) list[index] = item.copy(folder = clean)
        }
        save()
    }

    fun deleteFolder(folder: String) {
        if (folder.isBlank()) return
        list.indices.forEach { index ->
            val item = list[index]
            if (item.folder == folder) list[index] = item.copy(folder = "")
        }
        save()
    }

    fun remove(favorite: Favorite) {
        list -= favorite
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
        save()
    }

    private fun save() {
        val array = JSONArray(list.map { it.json() })
        preferences.edit { putString(FAVORITES, array.toString()) }
    }
}
