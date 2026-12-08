package app.magpie.browser.backup

import app.magpie.browser.favorite.Favorite
import app.magpie.browser.favorite.favorites
import app.magpie.browser.favorite.json
import app.magpie.browser.settings.Preference
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import app.magpie.browser.space.json
import app.magpie.browser.space.spaces
import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject

private const val APP = "magpie"
private const val FORMAT = 2
private const val LEGACY_FORMAT = 1
private const val PLATFORM = "android"
private const val BYTE_ORDER_MARK = "\uFEFF"
private const val INDENT_SPACES = 2
private const val NOT_MAGPIE = "This file isn't a Magpie backup."
private const val FROM_DESKTOP = "This backup is from Magpie for desktop. Restore it there; Android can't read desktop settings."

data class Backup(val settings: Map<String, Preference>, val spaces: List<Space>, val favorites: List<Favorite>) {
    fun json(): String = JSONObject()
        .put("app", APP)
        .put("format", FORMAT)
        .put("source_platform", PLATFORM)
        .put("spaces", JSONArray(spaces.map { it.json() }))
        .put("favorites", JSONArray(favorites.filter { it.folder.isEmpty() }.map { it.json() }))
        .put("bookmarks", encodedBookmarks(favorites))
        .put("settings", portableSettings(settings))
        .put("custom_filters", encodedCustomFilters(settings))
        .put(
            "platform_data",
            JSONObject().put("android_settings", JSONObject(settings.mapValues { it.value.json() })),
        )
        .toString(INDENT_SPACES)
}

sealed interface Parsed {
    data class Valid(val backup: Backup) : Parsed

    data class Invalid(val problem: String) : Parsed
}

private fun Preference.json(): Any = when (this) {
    is Preference.Text -> text
    is Preference.Switch -> on
    is Preference.Texts -> JSONArray(texts.sorted())
}

private fun preference(key: String, value: Any): Preference = when (value) {
    is String -> Preference.Text(value)
    is Boolean -> Preference.Switch(value)
    is JSONArray -> Preference.Texts((0 until value.length()).map(value::getString).toSet())
    else -> throw JSONException("setting $key has an unexpected value")
}

private fun preferences(json: JSONObject): Map<String, Preference> =
    json.keys().asSequence().associateWith { preference(it, json.get(it)) }

private fun textSetting(settings: Map<String, Preference>, key: String): String? =
    (settings[key] as? Preference.Text)?.text

private fun switchSetting(settings: Map<String, Preference>, key: String): Boolean? =
    (settings[key] as? Preference.Switch)?.on

private fun textsSetting(settings: Map<String, Preference>, key: String): Set<String> =
    (settings[key] as? Preference.Texts)?.texts.orEmpty()

private fun portableSettings(settings: Map<String, Preference>): JSONObject = JSONObject().apply {
    textSetting(settings, "search_engine")?.let { put("search_engine", it) }
    textSetting(settings, "theme")?.let { put("theme", it) }
    switchSetting(settings, "ad_block")?.let { put("shield_enabled", it) }
    switchSetting(settings, "https_only")?.let { put("https_only", it) }
    switchSetting(settings, "strip_tracking")?.let { put("strip_tracking", it) }
    switchSetting(settings, "global_privacy_control")?.let { put("global_privacy_control", it) }
    val paused = textsSetting(settings, "paused_sites")
    if (paused.isNotEmpty()) put("paused_sites", JSONArray(paused.sorted()))
    textSetting(settings, "sponsorblock")?.takeIf(String::isNotEmpty)?.let { put("sponsorblock", it) }
}

private fun encodedCustomFilters(settings: Map<String, Preference>): JSONObject {
    val rules = textSetting(settings, "custom_shield_rules")
        .orEmpty()
        .lineSequence()
        .map(String::trim)
        .filter(String::isNotEmpty)
        .toList()
    return JSONObject()
        .put("rules", JSONArray(rules))
        .put("subscriptions", JSONArray())
}

private fun encodedBookmarks(favorites: List<Favorite>): JSONArray {
    val grouped = favorites.filter { it.folder.isNotEmpty() }.groupBy(Favorite::folder)
    return JSONArray(
        grouped.entries.sortedBy { it.key }.map { (folder, items) ->
            JSONObject()
                .put("kind", "folder")
                .put("title", folder)
                .put(
                    "items",
                    JSONArray(
                        items.map { item ->
                            JSONObject()
                                .put("kind", "link")
                                .put("title", item.title)
                                .put("url", item.url)
                        },
                    ),
                )
        },
    )
}

private fun decodePortableSettings(json: JSONObject, customFilters: JSONObject?): Map<String, Preference> {
    val mapped = linkedMapOf<String, Preference>()
    if (json.has("search_engine") && !json.isNull("search_engine")) {
        mapped["search_engine"] = Preference.Text(json.getString("search_engine"))
    }
    if (json.has("theme") && !json.isNull("theme")) {
        mapped["theme"] = Preference.Text(json.getString("theme"))
    }
    if (json.has("shield_enabled") && !json.isNull("shield_enabled")) {
        mapped["ad_block"] = Preference.Switch(json.getBoolean("shield_enabled"))
    }
    if (json.has("https_only") && !json.isNull("https_only")) {
        mapped["https_only"] = Preference.Switch(json.getBoolean("https_only"))
    }
    if (json.has("strip_tracking") && !json.isNull("strip_tracking")) {
        mapped["strip_tracking"] = Preference.Switch(json.getBoolean("strip_tracking"))
    }
    if (json.has("global_privacy_control") && !json.isNull("global_privacy_control")) {
        mapped["global_privacy_control"] = Preference.Switch(json.getBoolean("global_privacy_control"))
    }
    json.optJSONArray("paused_sites")?.let { array ->
        val sites = (0 until array.length()).map(array::getString).toSet()
        if (sites.isNotEmpty()) mapped["paused_sites"] = Preference.Texts(sites)
    }
    if (json.has("sponsorblock") && !json.isNull("sponsorblock")) {
        mapped["sponsorblock"] = Preference.Text(json.getString("sponsorblock"))
    }
    customFilters?.optJSONArray("rules")?.let { array ->
        val rules = (0 until array.length()).map(array::getString).map(String::trim).filter(String::isNotEmpty)
        if (rules.isNotEmpty()) mapped["custom_shield_rules"] = Preference.Text(rules.joinToString("\n"))
    }
    return mapped
}

private fun decodeSpacesV2(array: JSONArray): List<Space> =
    (0 until array.length()).mapNotNull { index ->
        val entry = array.getJSONObject(index)
        if (entry.optBoolean("private", false)) return@mapNotNull null
        val id = entry.getString("id")
        val name = entry.getString("name")
        val profile = when {
            entry.has("profileId") -> Profile.Named(
                entry.getString("profileId"),
                entry.optString("profileLabel").ifBlank { name },
            )
            entry.optJSONObject("profile") != null -> entry.getJSONObject("profile").let {
                Profile.Named(it.getString("id"), it.getString("label"))
            }
            entry.optString("profile").isNotBlank() -> Profile.Named(entry.getString("profile"), name)
            else -> Profile.Named(id, name)
        }
        Space(id, name, profile)
    }

private fun flattenBookmarks(array: JSONArray, folder: String, into: MutableList<Favorite>) {
    for (index in 0 until array.length()) {
        val entry = array.getJSONObject(index)
        when (entry.optString("kind")) {
            "folder" -> {
                val title = entry.optString("title").trim()
                val nextFolder = if (folder.isEmpty()) title else if (title.isEmpty()) folder else "$folder / $title"
                entry.optJSONArray("items")?.let { flattenBookmarks(it, nextFolder, into) }
            }
            "link" -> {
                val url = entry.optString("url").trim()
                if (url.isNotEmpty()) {
                    into += Favorite(url, entry.optString("title").ifBlank { url }, folder)
                }
            }
        }
    }
}

private fun problem(json: JSONObject): String? {
    val format = json.optInt("format")
    return when {
        json.optString("app") != APP -> NOT_MAGPIE
        format > FORMAT -> "This backup is from a newer Magpie (format $format). Update Magpie to restore it."
        format == LEGACY_FORMAT && json.optString("platform") != PLATFORM -> FROM_DESKTOP
        format < LEGACY_FORMAT -> NOT_MAGPIE
        else -> null
    }
}

private fun decodedV1(json: JSONObject): Backup = Backup(
    settings = preferences(json.getJSONObject("settings")),
    spaces = spaces(json.getJSONArray("spaces")),
    favorites = favorites(json.getJSONArray("favorites")),
)

private fun decodedV2(json: JSONObject): Backup {
    val androidSettings = json.optJSONObject("platform_data")?.optJSONObject("android_settings")
    val settings = if (androidSettings != null) {
        preferences(androidSettings)
    } else {
        decodePortableSettings(json.optJSONObject("settings") ?: JSONObject(), json.optJSONObject("custom_filters"))
    }
    val spaces = json.optJSONArray("spaces")?.let(::decodeSpacesV2).orEmpty()
    val items = mutableListOf<Favorite>()
    json.optJSONArray("favorites")?.let { items += favorites(it) }
    json.optJSONArray("bookmarks")?.let { flattenBookmarks(it, "", items) }
    return Backup(settings = settings, spaces = spaces, favorites = items.distinctBy(Favorite::url))
}

private fun json(text: String): JSONObject? = try {
    JSONObject(text.removePrefix(BYTE_ORDER_MARK))
} catch (unreadable: JSONException) {
    null
}

fun parse(text: String): Parsed {
    val json = json(text) ?: return Parsed.Invalid(NOT_MAGPIE)
    problem(json)?.let { return Parsed.Invalid(it) }
    return try {
        val format = json.optInt("format")
        Parsed.Valid(if (format == LEGACY_FORMAT) decodedV1(json) else decodedV2(json))
    } catch (damaged: JSONException) {
        Parsed.Invalid("This backup is damaged: ${damaged.message}")
    }
}
