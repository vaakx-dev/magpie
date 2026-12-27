package app.magpie.browser.external

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AppsTest {
    private val browsers = setOf("com.android.chrome", "org.mozilla.firefox", "app.magpie.browser")

    @Test
    fun picksFirstNonBrowserNativeAppAndSkipsBrowsersSelfAndBlankLabels() {
        val youtube = ExternalApp("YouTube", "com.google.android.youtube")
        val candidates = listOf(
            ExternalApp("Magpie", "app.magpie.browser"),
            ExternalApp("Chrome", "com.android.chrome"),
            ExternalApp("   ", "com.example.nameless"),
            youtube,
            ExternalApp("Firefox", "org.mozilla.firefox"),
        )
        assertEquals(youtube, pickNonBrowserApp(candidates, browsers, selfPackage = "app.magpie.browser"))
    }

    @Test
    fun returnsNullWhenOnlyBrowsersOrSelfHandleLink() {
        val candidates = listOf(
            ExternalApp("Magpie", "app.magpie.browser"),
            ExternalApp("Chrome", "com.android.chrome"),
            ExternalApp("Firefox", "org.mozilla.firefox"),
        )
        assertNull(pickNonBrowserApp(candidates, browsers, selfPackage = "app.magpie.browser"))
    }
}
