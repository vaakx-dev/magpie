package app.magpie.browser.address

import app.magpie.browser.settings.SearchEngine
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder

const val AUTOCOMPLETE_DEBOUNCE_MS = 150L
private const val MIN_QUERY_LENGTH = 2
private const val MAX_REMOTE_SUGGESTIONS = 6
private const val CONNECT_TIMEOUT_MS = 2_000
private const val READ_TIMEOUT_MS = 2_000

internal fun autocompleteUrl(engine: SearchEngine, query: String): String? {
    val encoded = URLEncoder.encode(query, Charsets.UTF_8.name())
    return when (engine) {
        SearchEngine.DuckDuckGo -> "https://duckduckgo.com/ac/?q=$encoded&type=list"
        SearchEngine.Google -> "https://suggestqueries.google.com/complete/search?client=firefox&q=$encoded"
        SearchEngine.Brave -> "https://search.brave.com/api/suggest?q=$encoded"
        SearchEngine.Bing -> "https://api.bing.com/osjson.aspx?query=$encoded"
        SearchEngine.Kagi, SearchEngine.Custom -> null
    }
}

fun shouldFetchAutocomplete(query: String, privateMode: Boolean, enabled: Boolean, engine: SearchEngine): Boolean {
    if (privateMode || !enabled) return false
    val text = query.trim()
    if (text.length < MIN_QUERY_LENGTH || looksLikeAddress(text)) return false
    return autocompleteUrl(engine, text) != null
}

private fun phrases(items: JSONArray): List<String> =
    (0 until items.length())
        .mapNotNull { index ->
            when (val entry = items.opt(index)) {
                is String -> entry
                is JSONObject -> entry.optString("phrase")
                else -> null
            }
        }
        .map(String::trim)
        .filter(String::isNotEmpty)
        .distinctBy(String::lowercase)
        .take(MAX_REMOTE_SUGGESTIONS)

internal fun parseAutocomplete(body: String): List<String> = runCatching {
    val root = JSONArray(body)
    if (root.length() >= 2 && root.opt(1) is JSONArray) return@runCatching phrases(root.getJSONArray(1))
    phrases(root)
}.getOrElse { emptyList() }

private fun readBody(endpoint: String): String? {
    val connection = (URL(endpoint).openConnection() as HttpURLConnection).apply {
        requestMethod = "GET"
        connectTimeout = CONNECT_TIMEOUT_MS
        readTimeout = READ_TIMEOUT_MS
        setRequestProperty("Accept", "application/json")
    }
    return try {
        if (connection.responseCode !in 200..299) return null
        connection.inputStream.bufferedReader(Charsets.UTF_8).use { it.readText() }
    } finally {
        connection.disconnect()
    }
}

suspend fun fetchAutocomplete(
    query: String,
    engine: SearchEngine,
    privateMode: Boolean,
    enabled: Boolean = true,
): List<String> {
    if (!shouldFetchAutocomplete(query, privateMode, enabled, engine)) return emptyList()
    val endpoint = autocompleteUrl(engine, query.trim()) ?: return emptyList()
    return withContext(Dispatchers.IO) {
        try {
            readBody(endpoint)?.let(::parseAutocomplete).orEmpty()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (_: Throwable) {
            emptyList()
        }
    }
}
