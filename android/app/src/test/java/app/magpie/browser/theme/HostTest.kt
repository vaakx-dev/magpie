package app.magpie.browser.theme

import org.junit.Assert.assertEquals
import org.junit.Test

class HostTest {
    @Test
    fun bareAddressesLeadWithTheDomainAndKeepThePath() {
        assertEquals("example.org", bare("https://www.example.org/"))
        assertEquals("news.example.org/world/today?page=2#top", bare("http://news.example.org/world/today?page=2#top"))
        assertEquals("about:blank", bare("about:blank"))
    }
}
