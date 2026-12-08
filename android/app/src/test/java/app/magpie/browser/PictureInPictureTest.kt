package app.magpie.browser

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PictureInPictureTest {
    @Test
    fun entersPictureInPictureOnlyWhenFullscreenVideoIsPlaying() {
        assertTrue(shouldEnterPictureInPicture(fullScreen = true, playing = true))
        assertFalse(shouldEnterPictureInPicture(fullScreen = true, playing = false))
        assertFalse(shouldEnterPictureInPicture(fullScreen = false, playing = true))
        assertFalse(shouldEnterPictureInPicture(fullScreen = false, playing = false))
    }
}
