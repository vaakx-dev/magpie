package app.magpie.browser.browser

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ClosedTabsTest {
    private fun closed(space: String, number: Int, pinned: Boolean = false) =
        ClosedTab(space, SavedTab("https://example.com/$number", "Page $number", pinned = pinned, key = "key-$number"), number)

    private fun single(space: String, number: Int, pinned: Boolean = false): ClosedBatch {
        val entry = closed(space, number, pinned)
        return ClosedBatch(listOf(entry), selectedKey = entry.tab.key, activeSpace = space)
    }

    @Test
    fun undoesAtomicBatchesInLifoOrderPreservingOrderPinsAndSelection() {
        val tabs = ClosedTabs()
        val first = single("personal", 1)
        val batch = ClosedBatch(
            tabs = listOf(closed("personal", 2, pinned = true), closed("personal", 3), closed("personal", 4)),
            selectedKey = "key-3",
            activeSpace = "personal",
        )
        assertFalse(tabs.hasClosed)
        tabs.push(first)
        tabs.push(batch)
        assertEquals(2, tabs.count)
        assertEquals(3, tabs.lastBatchSize)
        assertTrue(tabs.hasClosed)

        val poppedBatch = tabs.pop()
        assertEquals(batch, poppedBatch)
        assertEquals(listOf("key-2", "key-3", "key-4"), poppedBatch?.tabs?.map { it.tab.key })
        assertEquals(listOf(true, false, false), poppedBatch?.tabs?.map { it.tab.pinned })
        assertEquals("key-3", poppedBatch?.selectedKey)
        assertEquals(1, tabs.count)
        assertEquals(1, tabs.lastBatchSize)

        assertEquals(first, tabs.pop())
        assertEquals(0, tabs.count)
        assertFalse(tabs.hasClosed)
        assertNull(tabs.pop())
    }

    @Test
    fun ignoresEmptyBatches() {
        val tabs = ClosedTabs()
        assertEquals(emptyList<ClosedTab>(), tabs.push(ClosedBatch(emptyList())))
        assertEquals(0, tabs.count)
        assertFalse(tabs.hasClosed)
    }

    @Test
    fun keepsNewestBatchesUpToLimitAndReturnsEvictedTabs() {
        val tabs = ClosedTabs()
        val firstBatch = ClosedBatch(listOf(closed("personal", 1), closed("personal", 2)))
        assertEquals(emptyList<ClosedTab>(), tabs.push(firstBatch))
        val evicted = (3..MAX_CLOSED_BATCHES + 2).flatMap { tabs.push(single("personal", it)) }
        assertEquals(listOf("key-1", "key-2"), evicted.map { it.tab.key })
        assertEquals(MAX_CLOSED_BATCHES, tabs.count)
        assertFalse(tabs.containsKey("key-1"))
        assertTrue(tabs.containsKey("key-3"))
    }

    @Test
    fun forgetsOnlyRemovedSpaceEntriesAndUpdatesRemainingBatches() {
        val tabs = ClosedTabs()
        tabs.push(ClosedBatch(listOf(closed("personal", 1), closed("work", 2)), selectedKey = "key-2", activeSpace = "work"))
        tabs.push(single("work", 3))
        assertTrue(tabs.containsKey("key-2"))
        assertTrue(tabs.containsKey("key-3"))

        val forgotten = tabs.forget("work")
        assertEquals(listOf("key-2", "key-3"), forgotten.map { it.tab.key })
        assertFalse(tabs.containsKey("key-2"))
        assertFalse(tabs.containsKey("key-3"))
        assertTrue(tabs.containsKey("key-1"))
        assertEquals(1, tabs.count)

        val remaining = tabs.pop()
        assertEquals(listOf("key-1"), remaining?.tabs?.map { it.tab.key })
        assertNull(remaining?.selectedKey)
        assertEquals("personal", remaining?.activeSpace)
    }
}
