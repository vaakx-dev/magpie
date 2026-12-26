package app.magpie.browser.address

import app.magpie.browser.favorite.Favorite
import app.magpie.browser.history.Visit
import app.magpie.browser.theme.bare
import app.magpie.browser.theme.host

enum class Source { Site, Search, Bookmark, History, Find }

data class Suggestion(val source: Source, val label: String, val detail: String, val target: String)

private const val RECENT_COUNT = 6
private const val MAX_SUGGESTIONS = 8
private const val MAX_LOCAL_WITH_REMOTE = 5
private const val MIN_COMPLETION_LENGTH = 2
private const val BOOKMARK_DOMAIN_WEIGHT = 3

private fun page(source: Source, url: String, title: String) = Suggestion(source, title.ifBlank { bare(url) }, bare(url), url)

private fun Favorite.suggestion() = page(Source.Bookmark, url, title)

private fun Visit.suggestion() = page(Source.History, url, title)

private fun typed(text: String): Suggestion =
    if (looksLikeAddress(text)) Suggestion(Source.Site, text, "Go to site", text) else Suggestion(Source.Search, text, "Search", text)

private fun Suggestion.matches(text: String): Boolean =
    label.contains(text, ignoreCase = true) || target.contains(text, ignoreCase = true)

private fun Suggestion.rank(lower: String): Int {
    val domain = host(target).lowercase()
    val stripped = bare(target).lowercase()
    val title = label.lowercase()
    return when {
        domain == lower || stripped == lower -> 0
        domain.startsWith(lower) -> 1
        stripped.startsWith(lower) -> 2
        title.startsWith(lower) -> 3
        domain.contains(lower) -> 4
        else -> 5
    }
}

private fun domainScores(bookmarks: List<Favorite>, visits: List<Visit>): Map<String, Int> {
    val scores = LinkedHashMap<String, Int>()
    bookmarks.forEach { favorite ->
        val domain = host(favorite.url).lowercase()
        if (domain.isNotEmpty()) scores[domain] = (scores[domain] ?: 0) + BOOKMARK_DOMAIN_WEIGHT
    }
    visits.forEach { visit ->
        val domain = host(visit.url).lowercase()
        if (domain.isNotEmpty()) scores[domain] = (scores[domain] ?: 0) + 1
    }
    return scores
}

fun domainCompletion(query: String, bookmarks: List<Favorite>, visits: List<Visit>): String? {
    val prefix = query.trim().lowercase()
    if (prefix.length < MIN_COMPLETION_LENGTH) return null
    if (prefix.any { it.isWhitespace() || it == '/' || it == ':' }) return null
    return domainScores(bookmarks, visits)
        .entries
        .filter { (domain, _) -> domain.startsWith(prefix) && domain.length > prefix.length }
        .sortedWith(compareByDescending<Map.Entry<String, Int>> { it.value }.thenBy { it.key.length })
        .firstOrNull()
        ?.key
}

private fun rankedPages(text: String, bookmarks: List<Favorite>, visits: List<Visit>): List<Suggestion> {
    val lower = text.lowercase()
    return (bookmarks.asSequence().map { it.suggestion() } + visits.asSequence().map { it.suggestion() })
        .filter { it.matches(text) }
        .distinctBy(Suggestion::target)
        .sortedBy { it.rank(lower) }
        .take(MAX_SUGGESTIONS - 1)
        .toList()
}

private fun remoteSuggestions(text: String, remote: List<String>): List<Suggestion> =
    remote.asSequence()
        .map(String::trim)
        .filter { it.isNotEmpty() && !it.equals(text, ignoreCase = true) }
        .distinctBy(String::lowercase)
        .map { Suggestion(Source.Search, it, "Search", it) }
        .toList()

fun suggestions(
    query: String,
    bookmarks: List<Favorite>,
    visits: List<Visit>,
    remote: List<String> = emptyList(),
    pageUrl: String? = null,
    localFirst: Boolean = true,
): List<Suggestion> {
    val text = query.trim()
    if (text.isEmpty()) return visits.take(RECENT_COUNT).map { it.suggestion() }
    val local = rankedPages(text, bookmarks, visits)
    val search = remoteSuggestions(text, remote)
    val rows = mutableListOf(typed(text))
    if (pageUrl != null && (pageUrl.startsWith("https://", true) || pageUrl.startsWith("http://", true))) {
        rows += Suggestion(Source.Find, "Find on page: \"$text\"", "", text)
    }
    val available = MAX_SUGGESTIONS - rows.size
    val keptLocal = local.take(maxOf(MAX_LOCAL_WITH_REMOTE, available - search.size))
    val keptSearch = search.take(available - keptLocal.size)
    return if (localFirst) rows + keptLocal + keptSearch else rows + keptSearch + keptLocal
}
