package app.magpie.browser.context

import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PeekTest {
    @Test
    fun quickSheetBackNavigatesBeforeReturningToCallerOnce() {
        val peek = Peek(Space.PRIVATE, "https://example.org")
        val actions = mutableListOf<String>()
        fun back() = peek.back({ actions.add("back") }, { actions.add("leave") })
        peek.navigate("https://example.org/story")
        peek.canGoBack = true
        back()
        assertEquals("https://example.org/story", peek.url)
        peek.navigate("https://example.org")
        peek.canGoBack = false
        back()
        back()
        assertNull(peek.url)
        assertEquals(listOf("back", "leave"), actions)
        peek.promote { _, _ -> error("Dismissed preview opened a tab") }
    }

    @Test
    fun quickSheetPromotesOnlyTheCurrentUrlToTheChosenSpace() {
        val work = Space("work", "Work", Profile.Named("profile", "Work"))
        val privatePeek = Peek(Space.PRIVATE, "https://example.org")
        privatePeek.promote(work) { _, _ -> error("Private location escaped to an ordinary Space") }
        assertEquals("https://example.org", privatePeek.url)
        val peek = Peek(work.copy(id = "personal"), "https://example.org")
        peek.navigate("https://example.org/story")
        val opened = mutableListOf<Pair<Space, String>>()
        peek.promote(work) { target, url -> opened.add(target to url) }
        peek.back({ error("Navigated after promotion") }, { error("Left after promotion") })
        assertNull(peek.url)
        assertEquals(listOf(work to "https://example.org/story"), opened)
    }

    @Test
    fun promotionUsesLatestWebLocationOnceInOriginalSpace() {
        val space = Space("work", "Work", Profile.Named("profile", "Work"))
        val peek = Peek(space, "https://example.org")
        assertNotEquals("profile", peek.contextId)
        peek.navigate("https://example.org/story")
        peek.navigate("intent://other")
        val opened = mutableListOf<Pair<Space, String>>()
        repeat(2) { peek.promote { target, url -> opened.add(target to url) } }
        assertEquals(listOf(space to "https://example.org/story"), opened)
        assertNull(peek.url)
    }

    @Test
    fun privatePreviewsAreIsolatedAndDismissalIsFinal() {
        val first = Peek(Space.PRIVATE, "https://example.org")
        val second = Peek(Space.PRIVATE, "https://example.org")
        assertNotEquals(first.contextId, second.contextId)
        first.dismiss()
        first.navigate("https://example.org/late")
        first.promote { _, _ -> error("Dismissed preview reopened") }
        assertNull(first.url)
        second.promote { target, _ -> assertEquals(Space.PRIVATE, target) }
    }
}
