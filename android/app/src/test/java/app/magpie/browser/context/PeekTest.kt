package app.magpie.browser.context

import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PeekTest {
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
