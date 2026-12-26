package app.magpie.browser.media

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class PictureTest {
    @Test
    fun respectsVideoOrientationAndAndroidLimits() {
        assertEquals(VideoRatio(16, 9), videoRatio(0, 1080))
        assertEquals(VideoRatio(16, 9), videoRatio(720, -1))
        assertEquals(VideoRatio(1080, 1920), videoRatio(1080, 1920))
        assertEquals(VideoRatio(239, 100), videoRatio(Long.MAX_VALUE, 1))
        assertEquals(VideoRatio(100, 239), videoRatio(1, Long.MAX_VALUE))
        val large = videoRatio(Long.MAX_VALUE / 2, Long.MAX_VALUE)
        assertTrue(large.width.toDouble() / large.height in 0.499..0.501)
    }
}
