package app.magpie.browser.blueprint

import app.magpie.browser.menu.Button
import app.magpie.browser.menu.Command
import app.magpie.browser.menu.Layout
import app.magpie.browser.menu.Placement
import app.magpie.browser.menu.Presentation
import app.magpie.browser.menu.migrateLegacy
import app.magpie.browser.privacy.ShieldPreset
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.HomeAction
import app.magpie.browser.settings.MenuStyle
import app.magpie.browser.settings.SearchEngine
import app.magpie.browser.settings.ThemeMode
import app.magpie.browser.settings.placement
import com.google.gson.Strictness
import com.google.gson.stream.JsonReader
import com.google.gson.stream.JsonToken
import java.io.InputStream
import java.io.InputStreamReader
import org.json.JSONArray
import org.json.JSONObject

private const val KIND = "magpie.blueprint"
private const val LIMIT = 256 * 1024
private const val MAX_DEPTH = 64

private fun JsonReader.value(depth: Int): Any {
    require(depth <= MAX_DEPTH)
    return when (peek()) {
        JsonToken.BEGIN_OBJECT -> {
            beginObject()
            val fields = JSONObject()
            while (hasNext()) {
                val key = nextName()
                require(!fields.has(key))
                fields.put(key, value(depth + 1))
            }
            endObject()
            fields
        }
        JsonToken.BEGIN_ARRAY -> {
            beginArray()
            val items = JSONArray()
            while (hasNext()) items.put(value(depth + 1))
            endArray()
            items
        }
        JsonToken.STRING -> nextString()
        JsonToken.BOOLEAN -> nextBoolean()
        JsonToken.NUMBER -> nextString().toIntOrNull() ?: JSONObject.NULL
        JsonToken.NULL -> { nextNull(); JSONObject.NULL }
        else -> throw IllegalArgumentException()
    }
}

private fun document(input: InputStream): JSONObject {
    val bytes = input.readBytesBounded()
    val reader = JsonReader(InputStreamReader(bytes.inputStream(), Charsets.UTF_8.newDecoder()))
    reader.strictness = Strictness.STRICT
    val root = reader.value(0)
    require(root is JSONObject && reader.peek() == JsonToken.END_DOCUMENT)
    require(root.opt("kind") == KIND && root.opt("schema_version") == 1)
    return root
}

private fun InputStream.readBytesBounded(): ByteArray {
    val buffer = ByteArray(LIMIT + 1)
    var size = 0
    while (size <= LIMIT) {
        val count = read(buffer, size, buffer.size - size)
        if (count < 0) return buffer.copyOf(size)
        require(count > 0)
        size += count
    }
    throw IllegalArgumentException()
}

private fun Command.slot() = "android.$id"
private fun Command.gesture(name: String) = "gesture:toolbar:$id:$name"
private fun SearchEngine.provider() = "public.${name.lowercase()}"

private fun Layout.write(root: JSONObject) {
    val slots = JSONObject()
    val bindings = JSONObject()
    fun place(surface: String, commands: List<Command>) {
        commands.forEachIndexed { index, command ->
            val after = commands.getOrNull(index - 1)?.slot() ?: JSONObject.NULL
            slots.put(command.slot(), JSONObject().put("state", "place").put("surface", surface).put("action", command.id).put("after", after))
        }
    }
    place("toolbar", taps)
    place("quick", quick)
    place("tools", tools)
    place("menu", body)
    bar.forEach { button ->
        fun bind(name: String, action: Command?) {
            val state = if (action == null) "unbind" else "bind"
            bindings.put(button.tap.gesture(name), JSONObject().put("state", state).put("action", action?.id))
        }
        bind("hold", button.hold)
        bind("inward", button.inward)
    }
    root.put("slots", slots).put("bindings", bindings)
}

internal fun Customization.encode(): String {
    val values = JSONObject()
        .put("appearance.theme", theme.name.lowercase())
        .put("chrome.address_edge", layout.placement.edge.name.lowercase())
        .put("chrome.menu_style", layout.style.name.lowercase())
        .put("android.separate_toolbar", layout.placement.separate)
        .put("android.layout_version", 2)
        .put("android.full_path", layout.fullPath)
        .put("android.floating_bar", layout.floatingBar)
        .put("android.presentation", layout.presentation.name.lowercase())
        .put("android.force_dark", dark)
        .put("android.home_favorites", favorites)
        .put("android.home_recent", recent)
        .put("android.home_actions", JSONArray(actions.map { it.name.lowercase() }))
        .put("android.shield_preset", shield.preset?.name?.lowercase())
    val root = JSONObject().put("kind", KIND).put("schema_version", 1).put("values", values)
    if (search != SearchEngine.Custom) root.put("search_providers", JSONArray().put(search.provider()))
    layout.write(root)
    return root.toString(2)
}

private fun JSONObject.commands(surface: String): List<Command> {
    val next = mutableMapOf<Any, Command>()
    for (command in Command.entries) {
        val item = optJSONObject(command.slot()) ?: continue
        if (item.opt("surface") != surface) continue
        require(item.opt("action") == command.id && item.opt("state") == "place")
        require(next.put(item.get("after"), command) == null)
    }
    val commands = mutableListOf<Command>()
    var anchor: Any = JSONObject.NULL
    while (next.isNotEmpty()) {
        val command = requireNotNull(next.remove(anchor))
        commands.add(command)
        anchor = command.slot()
    }
    return commands
}

private inline fun <reified T : Enum<T>> JSONObject.choice(key: String): T? =
    enumValues<T>().find { it.name.lowercase() == opt(key) }

private fun JSONObject.layout(values: JSONObject, previous: Layout): Layout {
    val slots = optJSONObject("slots")
    val bindings = optJSONObject("bindings")
    val placed = slots?.takeIf { Command.entries.any { command -> it.has(command.slot()) } }
    val version = if (values.has("android.layout_version")) values.getInt("android.layout_version") else 1
    require(version in 1..2 && (version == 1 || placed != null))
    if (placed != null) for (command in Command.entries) {
        if (!placed.has(command.slot())) continue
        val surface = placed.getJSONObject(command.slot()).getString("surface")
        require(surface in listOf("toolbar", "menu", "quick", "tools"))
    }
    val bar = (placed?.commands("toolbar") ?: previous.taps).map { tap ->
        val button = previous.bar.find { it.tap == tap }
        fun binding(key: String, fallback: Command?): Command? {
            val item = bindings?.optJSONObject(tap.gesture(key)) ?: return fallback
            return when (item.opt("state") as? String) {
                "unbind" -> null
                "bind" -> Command.entries.first { it.id == item.opt("action") }
                else -> fallback
            }
        }
        Button(tap, binding("hold", button?.hold), binding("inward", button?.inward))
    }
    val edge = values.choice<Edge>("chrome.address_edge")
    val placement = when {
        edge == null -> previous.placement
        values.opt("android.separate_toolbar") != true -> edge.placement()
        edge == Edge.Top -> Placement.Split
        else -> Placement.TwoRow
    }
    return Layout(
        bar = bar,
        quick = placed?.commands("quick") ?: previous.quick,
        body = placed?.commands("menu") ?: previous.body,
        placement = placement,
        fullPath = values.opt("android.full_path") as? Boolean ?: previous.fullPath,
        presentation = values.choice<Presentation>("android.presentation") ?: previous.presentation,
        style = values.choice<MenuStyle>("chrome.menu_style") ?: previous.style,
        tools = placed?.commands("tools") ?: previous.tools,
        floatingBar = values.opt("android.floating_bar") as? Boolean ?: previous.floatingBar,
    ).let { if (placed != null && version == 1) it.migrateLegacy() else it }
}

internal fun decode(input: InputStream, previous: Customization): Customization {
    val root = document(input)
    val values = root.optJSONObject("values") ?: JSONObject()
    val providers = root.optJSONArray("search_providers")
    val actions = values.optJSONArray("android.home_actions")
    val preset = values.choice<ShieldPreset>("android.shield_preset")
    return previous.copy(
        layout = root.layout(values, previous.layout),
        theme = values.choice<ThemeMode>("appearance.theme") ?: previous.theme,
        dark = values.opt("android.force_dark") as? Boolean ?: previous.dark,
        favorites = values.opt("android.home_favorites") as? Boolean ?: previous.favorites,
        recent = values.opt("android.home_recent") as? Boolean ?: previous.recent,
        actions = actions?.let { array ->
            val ids = List(array.length(), array::opt).toSet()
            HomeAction.entries.filterTo(mutableSetOf()) { it.name.lowercase() in ids }
        } ?: previous.actions,
        search = SearchEngine.entries.find { it != SearchEngine.Custom && it.provider() == providers?.opt(0) } ?: previous.search,
        shield = preset?.takeUnless { it == previous.shield.preset }?.let { Shield(it.ads, it.tracking, it.hidesCosmetics) } ?: previous.shield,
    )
}
