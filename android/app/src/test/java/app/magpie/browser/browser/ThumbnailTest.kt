package app.magpie.browser.browser

import androidx.compose.ui.unit.IntSize
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ThumbnailTest {
    @Test
    fun aPageShrinksToThumbnailWidthKeepingItsShape() {
        assertEquals(IntSize(480, 1066), thumbnailSize(IntSize(1080, 2400)))
        assertEquals(IntSize(480, 1), thumbnailSize(IntSize(4000, 2)))
    }

    @Test
    fun aPageWithNoAreaHasNoThumbnail() {
        assertNull(thumbnailSize(IntSize(0, 2400)))
        assertNull(thumbnailSize(IntSize(1080, 0)))
    }
}
