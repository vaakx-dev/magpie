package app.magpie.browser.browser

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ClosedTabsTest {
    private fun closed(space: String, number: Int) =
        ClosedTab(space, SavedTab("https://example.com/$number", "Page $number", key = "key-$number"), number)

    private fun ClosedTabs.drain(): List<String> = generateSequence { pop() }.map { it.tab.url }.toList()

    @Test
    fun undoesTheMostRecentCloseFirstAndStopsAnnouncingIt() {
        val tabs = ClosedTabs()
        val first = closed("personal", 1)
        val second = closed("personal", 2)
        tabs.push(first)
        tabs.push(second)
        assertEquals(second, tabs.announced)
        assertEquals(second, tabs.pop())
        assertNull(tabs.announced)
        assertEquals(first, tabs.pop())
        assertNull(tabs.pop())
    }

    @Test
    fun keepsOnlyTheNewestClosesAndReturnsEvictedEntries() {
        val tabs = ClosedTabs()
        val evicted = (1..MAX_CLOSED_TABS + 5).mapNotNull { tabs.push(closed("personal", it)) }
        assertEquals((1..5).map { "key-$it" }, evicted.map { it.tab.key })
        val expected = (MAX_CLOSED_TABS + 5 downTo 6).map { "https://example.com/$it" }
        assertEquals(expected, tabs.drain())
    }

    @Test
    fun forgetsClosesFromARemovedSpaceAndTracksUndoKeys() {
        val tabs = ClosedTabs()
        tabs.push(closed("personal", 1))
        tabs.push(closed("work", 2))
        assertEquals(true, tabs.containsKey("key-2"))
        val forgotten = tabs.forget("work")
        assertEquals(listOf("key-2"), forgotten.map { it.tab.key })
        assertEquals(false, tabs.containsKey("key-2"))
        assertNull(tabs.announced)
        assertEquals(listOf("https://example.com/1"), tabs.drain())
    }
}
