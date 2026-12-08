package app.magpie.browser.browser

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File

class ThumbnailStoreTest {
    @get:Rule
    val folder = TemporaryFolder()

    private fun store(): ThumbnailStore = ThumbnailStore(File(folder.root, "thumbnails"))

    @Test
    fun savesLoadsAndDeletesThumbnailsByKey() {
        val store = store()
        val payload = byteArrayOf(1, 2, 3, 4, 5)

        assertTrue(store.saveBytes("tab-1", payload))
        assertArrayEquals(payload, store.loadBytes("tab-1"))

        store.delete("tab-1")
        assertNull(store.loadBytes("tab-1"))
    }

    @Test
    fun pruneRemovesOrphansAndTempFilesWhileKeepingLiveKeys() {
        val dir = File(folder.root, "thumbnails")
        val store = ThumbnailStore(dir)
        assertTrue(store.saveBytes("keep-a", byteArrayOf(10)))
        assertTrue(store.saveBytes("keep-b", byteArrayOf(20)))
        assertTrue(store.saveBytes("orphan", byteArrayOf(30)))
        val strayTemp = File(dir, "keep-a.tmp").apply { writeBytes(byteArrayOf(99)) }

        store.prune(setOf("keep-a", "keep-b"))

        assertArrayEquals(byteArrayOf(10), store.loadBytes("keep-a"))
        assertArrayEquals(byteArrayOf(20), store.loadBytes("keep-b"))
        assertNull(store.loadBytes("orphan"))
        assertFalse(strayTemp.exists())
    }

    @Test
    fun clearRemovesAllStoredThumbnails() {
        val store = store()
        assertTrue(store.saveBytes("tab-a", byteArrayOf(1)))
        assertTrue(store.saveBytes("tab-b", byteArrayOf(2)))

        store.clear()

        assertNull(store.loadBytes("tab-a"))
        assertNull(store.loadBytes("tab-b"))
    }

    @Test
    fun rejectsInvalidAndTraversalKeys() {
        val store = store()
        assertFalse(store.saveBytes("", byteArrayOf(1)))
        assertFalse(store.saveBytes("../escape", byteArrayOf(1)))
        assertFalse(store.saveBytes("a/b", byteArrayOf(1)))
        assertNull(store.loadBytes("../escape"))
    }
}
