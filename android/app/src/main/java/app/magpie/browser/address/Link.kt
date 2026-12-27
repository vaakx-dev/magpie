package app.magpie.browser.address

import android.content.Intent
import app.magpie.browser.favicon.Origin

private val WEB = Regex("^https?://", RegexOption.IGNORE_CASE)
private val SHARED_URL = Regex("https?://\\S+", RegexOption.IGNORE_CASE)
private const val TRAILING_PUNCTUATION = ".,;:!?)]}>\"'"

sealed interface Incoming {
    enum class Launch(val action: String, val privately: Boolean, val typing: Boolean) : Incoming {
        Search("app.magpie.browser.SEARCH", false, true),
        PrivateSearch("app.magpie.browser.PRIVATE_SEARCH", true, true),
        NewTab("app.magpie.browser.NEW_TAB", false, false),
        NewPrivateTab("app.magpie.browser.NEW_PRIVATE_TAB", true, false),
    }

    data class Url(val url: String) : Incoming

    data class QuickSheet(val url: String) : Incoming

    data class Query(val text: String) : Incoming
}

fun link(action: String?, data: String?): String? =
    data?.takeIf { action == Intent.ACTION_VIEW && WEB.containsMatchIn(it) }

private fun sharedIncoming(text: String?): Incoming? {
    val trimmed = text?.trim().orEmpty()
    if (trimmed.isEmpty()) return null
    val match = SHARED_URL.find(trimmed)?.value?.trimEnd { it in TRAILING_PUNCTUATION }
    return if (match != null) Incoming.Url(match) else Incoming.Query(trimmed)
}

private fun processTextIncoming(text: String?): Incoming? {
    val trimmed = text?.trim().orEmpty()
    if (trimmed.isEmpty()) return null
    return if (WEB.containsMatchIn(trimmed) && !trimmed.any(Char::isWhitespace)) {
        Incoming.Url(trimmed)
    } else {
        Incoming.Query(trimmed)
    }
}

fun incoming(action: String?, data: String?, sharedText: String?, processText: String?, quickSheet: Boolean = false): Incoming? = when (action) {
    Intent.ACTION_VIEW -> link(action, data)?.let { url ->
        when {
            !quickSheet -> Incoming.Url(url)
            Origin.of(url) != null -> Incoming.QuickSheet(url)
            else -> null
        }
    }
    Intent.ACTION_SEND -> sharedIncoming(sharedText)
    Intent.ACTION_PROCESS_TEXT -> processTextIncoming(processText)
    else -> Incoming.Launch.entries.find { it.action == action }
}
