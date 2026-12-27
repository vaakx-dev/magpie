package app.magpie.browser.address

import android.content.Intent
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class LinkTest {
    @Test
    fun onlyOptedInWebViewsUseQuickSheet() {
        for (url in listOf("HTTP://example.org", "https://example.org/path?q=2")) {
            assertEquals(Incoming.Url(url), incoming(Intent.ACTION_VIEW, url, null, null))
            assertEquals(Incoming.QuickSheet(url), incoming(Intent.ACTION_VIEW, url, null, null, quickSheet = true))
            assertEquals(Incoming.Url(url), incoming(Intent.ACTION_SEND, null, url, null, quickSheet = true))
            assertEquals(Incoming.Url(url), incoming(Intent.ACTION_PROCESS_TEXT, null, null, url, quickSheet = true))
        }
        for (url in listOf(null, "https://", "https:///path", "file:///path", "javascript:alert(1)")) {
            assertNull(incoming(Intent.ACTION_VIEW, url, null, null, quickSheet = true))
        }
    }

    @Test
    fun opensWebLinksFromViewIntents() {
        assertEquals("https://en.wikipedia.org/wiki/Magpie", link(Intent.ACTION_VIEW, "https://en.wikipedia.org/wiki/Magpie"))
        assertEquals("HTTP://example.com", link(Intent.ACTION_VIEW, "HTTP://example.com"))
    }

    @Test
    fun ignoresOtherActionsAndMissingData() {
        assertNull(link(Intent.ACTION_MAIN, "https://example.com"))
        assertNull(link(Intent.ACTION_VIEW, null))
    }

    @Test
    fun rejectsUnsafeSchemes() {
        assertNull(link(Intent.ACTION_VIEW, "javascript:alert(1)"))
        assertNull(link(Intent.ACTION_VIEW, "file:///data/data/app.magpie.browser/files/secret"))
        assertNull(link(Intent.ACTION_VIEW, "about:config"))
    }

    @Test
    fun parsesSharedTextAndProcessTextIntents() {
        assertEquals(
            Incoming.Url("https://magpie.example/article"),
            incoming(Intent.ACTION_SEND, null, "Check this out: https://magpie.example/article.", null),
        )
        assertEquals(
            Incoming.Query("rust borrow checker"),
            incoming(Intent.ACTION_SEND, null, "  rust borrow checker  ", null),
        )
        assertNull(incoming(Intent.ACTION_SEND, null, "   ", null))

        assertEquals(
            Incoming.Url("https://example.org/docs"),
            incoming(Intent.ACTION_PROCESS_TEXT, null, null, "  https://example.org/docs "),
        )
        assertEquals(
            Incoming.Query("magpie browser"),
            incoming(Intent.ACTION_PROCESS_TEXT, null, null, "magpie browser"),
        )
        assertNull(incoming(Intent.ACTION_PROCESS_TEXT, null, null, ""))
    }
}
