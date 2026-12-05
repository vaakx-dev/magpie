package app.magpie.browser.password

enum class Tap { Fill, Open }

data class Section(val title: String, val logins: List<Login>, val tap: Tap)

data class Listing(val site: String?, val matches: List<Login>, val results: List<Login>, val query: String)

private fun othersTitle(query: String): String = if (query.isEmpty()) "All logins" else "Other results"

private fun othersTap(site: String?, query: String): Tap = if (site != null && query.isNotEmpty()) Tap.Fill else Tap.Open

fun sections(listing: Listing): List<Section> {
    val (site, matches, results, query) = listing
    val found = results.map(Login::id).toSet()
    val siteLogins = if (site == null) emptyList() else matches.filter { it.id in found }
    val siteIds = siteLogins.map(Login::id).toSet()
    val others = results.filterNot { it.id in siteIds }
    return listOfNotNull(
        siteLogins.takeIf { it.isNotEmpty() }?.let { Section("For $site", it, Tap.Fill) },
        others.takeIf { it.isNotEmpty() }?.let { Section(othersTitle(query), it, othersTap(site, query)) },
    )
}
