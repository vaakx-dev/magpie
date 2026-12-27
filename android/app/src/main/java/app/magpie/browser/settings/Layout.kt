package app.magpie.browser.settings

import app.magpie.browser.menu.Button
import app.magpie.browser.menu.Command
import app.magpie.browser.menu.Layout
import app.magpie.browser.menu.Placement
import app.magpie.browser.menu.Presentation
import app.magpie.browser.menu.Preset
import app.magpie.browser.menu.preset
import org.json.JSONArray
import org.json.JSONObject

internal fun Edge.placement() = if (this == Edge.Top) Placement.Top else Placement.Bottom

internal fun legacyLayout(style: MenuStyle, side: MenuSide, edge: Edge): Layout {
    val layout = preset(Preset.Magpie)
    return layout.copy(
        style = style,
        placement = edge.placement(),
        bar = if (side == MenuSide.Left) layout.bar.reversed() else layout.bar,
    )
}

internal fun Layout.encode(): String = JSONObject()
    .put("version", 1)
    .put("placement", placement.name)
    .put("fullPath", fullPath)
    .put("style", style.name)
    .put("presentation", presentation.name)
    .put("bar", JSONArray(bar.map { JSONObject().put("tap", it.tap.id).put("hold", it.hold?.id).put("inward", it.inward?.id) }))
    .put("quick", JSONArray(quick.map(Command::id)))
    .put("body", JSONArray(body.map(Command::id)))
    .toString()

private fun command(id: String) = Command.entries.first { it.id == id }

private fun JSONArray.commands() = List(length()) { command(getString(it)) }

internal fun decodeLayout(value: String?): Layout? {
    if (value == null) return null
    return runCatching {
        val json = JSONObject(value)
        require(json.getInt("version") == 1)
        val bar = json.getJSONArray("bar")
        Layout(
            bar = List(bar.length()) { index ->
                val item = bar.getJSONObject(index)
                fun optional(key: String) = if (item.has(key)) command(item.getString(key)) else null
                Button(command(item.getString("tap")), optional("hold"), optional("inward"))
            },
            quick = json.getJSONArray("quick").commands(),
            body = json.getJSONArray("body").commands(),
            placement = Placement.valueOf(json.getString("placement")),
            fullPath = json.getBoolean("fullPath"),
            presentation = Presentation.valueOf(json.getString("presentation")),
            style = MenuStyle.valueOf(json.getString("style")),
        )
    }.getOrNull()
}
