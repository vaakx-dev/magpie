package app.magpie.browser.site

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import app.magpie.browser.favicon.Origin
import app.magpie.browser.storage.JsonFile
import org.json.JSONArray
import org.json.JSONObject

private val ID = Regex("#[a-zA-Z_][a-zA-Z0-9_-]{0,127}")
private val CHILD = Regex("[a-z][a-z0-9-]{0,63}:nth-of-type[(][1-9][0-9]{0,5}[)]")
private const val MAX_ITEMS = 200

private fun validSelector(selector: String): Boolean {
    if (selector.length !in 2..1024) return false
    val steps = selector.split('>')
    val root = steps.first()
    if (root != "body" && !ID.matches(root)) return false
    if (root == "body" && steps.size == 1) return false
    return steps.drop(1).all(CHILD::matches)
}

private fun readRules(json: JSONObject): Map<Origin, List<String>> = buildMap {
    for (key in json.keys()) {
        val origin = Origin.of(key) ?: continue
        val values = json.optJSONArray(key) ?: continue
        val rules = (0 until values.length()).asSequence().map { values.optString(it) }
            .filter(::validSelector).distinct().take(MAX_ITEMS).toList()
        if (rules.isNotEmpty()) put(origin, rules)
    }
}

internal class HiddenItems(private val file: JsonFile? = null) {
    private val stored = file?.read { it }
    private var rules by mutableStateOf(stored?.let(::readRules).orEmpty())
    private var paused by mutableStateOf(rules.keys.filter { stored?.optJSONObject("paused")?.optBoolean(it.value) == true }.toSet())

    fun active(origin: Origin) = at(origin).isNotEmpty() && origin !in paused

    fun pause(origin: Origin, value: Boolean) {
        if (at(origin).isEmpty() || value == (origin in paused)) return
        paused = if (value) paused + origin else paused - origin
        save(rules)
    }

    fun at(origin: Origin): List<String> = rules[origin].orEmpty()

    fun hide(origin: Origin, selector: String): Boolean {
        val items = at(origin)
        if (!validSelector(selector) || selector in items || items.size >= MAX_ITEMS) return false
        save(rules + (origin to (items + selector)))
        return true
    }

    fun undo(origin: Origin, selector: String) {
        val remaining = at(origin) - selector
        if (remaining.isEmpty()) reset(origin) else save(rules + (origin to remaining))
    }

    fun reset(origin: Origin) = save(rules - origin)

    fun clear() = save(emptyMap())

    private fun save(updated: Map<Origin, List<String>>) {
        rules = updated
        paused = paused.intersect(updated.keys)
        val disabled = paused
        file?.write {
            JSONObject().apply {
                updated.forEach { (origin, items) -> put(origin.value, JSONArray(items)) }
                if (disabled.isNotEmpty()) put("paused", JSONObject().apply { disabled.forEach { put(it.value, true) } })
            }
        }
    }

    fun flush() = file?.flush()
}
