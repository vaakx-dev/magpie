package app.magpie.browser.clipboard

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.PersistableBundle

private const val EXTRA_IS_SENSITIVE = "android.content.extra.IS_SENSITIVE"
private val LINE_BREAK = Regex("[\r\n\u0085\u2028\u2029]+")
private val BREAK_WITH_SPACE = Regex("[ \\t]*[\r\n\u0085\u2028\u2029]+[ \\t]*")
private val WRAPPED_URL = Regex("^(?:https?|file)://\\S+$|^(?:about|data|view-source|resource|moz-extension):\\S+$", RegexOption.IGNORE_CASE)

enum class Content { Plain, Secret }

private fun ClipData.markSecret() {
    description.extras = PersistableBundle().apply { putBoolean(EXTRA_IS_SENSITIVE, true) }
}

fun copy(context: Context, label: String, text: String, content: Content) {
    val clip = ClipData.newPlainText(label, text)
    if (content == Content.Secret) clip.markSecret()
    context.getSystemService(ClipboardManager::class.java).setPrimaryClip(clip)
}

fun paste(context: Context): String? {
    val manager = context.getSystemService(ClipboardManager::class.java) ?: return null
    val clip = manager.primaryClip ?: return null
    if (clip.itemCount == 0) return null
    val sensitive = clip.description.extras?.getBoolean(EXTRA_IS_SENSITIVE) == true
    return pasteText(sensitive) { clip.getItemAt(0).text }
}

private fun normalizePaste(raw: String): String? {
    val trimmed = raw.trim()
    if (trimmed.isEmpty()) return null
    if (!LINE_BREAK.containsMatchIn(trimmed)) return trimmed
    val joined = LINE_BREAK.replace(trimmed, "")
    if (WRAPPED_URL.matches(joined)) return joined
    return BREAK_WITH_SPACE.replace(trimmed, " ").ifEmpty { null }
}

internal fun pasteText(sensitive: Boolean, read: () -> CharSequence?): String? {
    if (sensitive) return null
    val raw = read()?.toString() ?: return null
    return normalizePaste(raw)
}
