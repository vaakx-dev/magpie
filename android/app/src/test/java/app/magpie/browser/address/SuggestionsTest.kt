package app.magpie.browser.address

import app.magpie.browser.favorite.Favorite
import app.magpie.browser.history.Visit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SuggestionsTest {
    private val bookmarks = listOf(Favorite("https://news.example.org/", "Morning news"), Favorite("https://maps.example.com/", "Maps"))
    private val visits = listOf(
        Visit("https://news.example.org/", "Morning news", 0),
        Visit("https://example.org/magpies", "All about magpies", 0),
        Visit("https://example.org/crows", "", 0),
    )

    @Test
    fun findPreservesTheTrimmedTermOnlyForWebPagesAndDoesNotDisplaceTheTypedAction() {
        fun results(query: String, page: String?) = suggestions(query, bookmarks, visits, pageUrl = page)
        val find = results("  NEWS ", "https://example.org")[1]
        assertEquals(Suggestion(Source.Find, "Find on page: \"NEWS\"", "", "NEWS"), find)
        assertEquals(Source.Search, results("news", "http://example.org").first().source)
        assertEquals(emptyList<Suggestion>(), results(" ", "https://example.org").filter { it.source == Source.Find })
        listOf(null, "about:blank", "file:///local").forEach { page ->
            assertEquals(listOf(Source.Search, Source.Bookmark), results("news", page).map { it.source })
        }
    }

    @Test
    fun localPreferenceOrdersTheSameSetOfSuggestions() {
        fun targets(local: Boolean) = suggestions("news", bookmarks, visits, listOf("news today"), localFirst = local).map { it.target }
        assertEquals(listOf("news", "https://news.example.org/", "news today"), targets(true))
        assertEquals(listOf("news", "news today", "https://news.example.org/"), targets(false))
    }

    @Test
    fun anEmptyQueryShowsRecentHistory() {
        val recent = suggestions("  ", bookmarks, visits)

        assertEquals(visits.map { it.url }, recent.map { it.target })
        assertEquals("example.org/crows", recent.last().label)
    }

    @Test
    fun typedTextComesFirstThenMatchingBookmarksAndHistoryOncePerPage() {
        val matches = suggestions(" news ", bookmarks, visits)

        assertEquals(
            listOf(Suggestion(Source.Search, "news", "Search", "news"), Suggestion(Source.Bookmark, "Morning news", "news.example.org", "https://news.example.org/")),
            matches,
        )
    }

    @Test
    fun anAddressIsOfferedAsASiteAndMatchesUrls() {
        val matches = suggestions("example.org/magpies", bookmarks, visits)

        assertEquals(listOf(Source.Site, Source.History), matches.map { it.source })
        assertEquals("All about magpies", matches.last().label)
    }

    @Test
    fun exactAndPrefixHostMatchesRankAboveSubstringMatches() {
        val history = listOf(
            Visit("https://blog.example.org/about-git", "About git", 0),
            Visit("https://docs.example.org/git-guide", "Git guide", 0),
            Visit("https://github.com/vaakx-dev/magpie", "Magpie", 0),
            Visit("https://git.org/", "Git", 0),
        )

        val matches = suggestions("git", emptyList(), history).drop(1).map { it.target }

        assertEquals(
            listOf(
                "https://github.com/vaakx-dev/magpie",
                "https://git.org/",
                "https://docs.example.org/git-guide",
                "https://blog.example.org/about-git",
            ),
            matches,
        )
    }

    @Test
    fun returnsUpToEightSuggestionsIncludingTypedAndRemote() {
        val history = (1..10).map { Visit("https://site$it.example.org/", "Kotlin $it", 0) }
        val remote = listOf("kotlin", "kotlin coroutines", "kotlin compose", "kotlin multiplatform")

        val localOnly = suggestions("kotlin", emptyList(), history)
        val combined = suggestions("kotlin", emptyList(), history, remote)

        assertEquals(8, localOnly.size)
        assertEquals(8, combined.size)
        assertEquals(listOf("kotlin coroutines", "kotlin compose"), combined.takeLast(2).map { it.target })
    }

    @Test
    fun domainCompletionSuggestsTopVisitedMatchingDomain() {
        val favs = listOf(Favorite("https://www.youtube.com", "YouTube"))
        val history = listOf(
            Visit("https://youtrack.example.com/issues", "Issues", 0),
            Visit("https://www.youtube.com/watch?v=1", "Video", 0),
        )

        assertEquals("youtube.com", domainCompletion("you", favs, history))
        assertNull(domainCompletion("youtube.com", favs, history))
        assertNull(domainCompletion("y", favs, history))
        assertNull(domainCompletion("you tube", favs, history))
    }
}
