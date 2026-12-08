package app.magpie.browser.download

import app.magpie.browser.storage.Retention
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RecordTest {
    @Test
    fun roundTripsFinishedAndFailedDownloads() {
        val records = listOf(
            Record("report.pdf", "application/pdf", 2048, Progress.Done, 2048, "content://media/external/downloads/7", "https://example.com/report.pdf"),
            Record("stream.bin", "application/octet-stream", null, Progress.Failed, 512, null, "https://example.com/stream.bin"),
            Record("archive.zip", "application/zip", 4096, Progress.Paused, 1024, null, "https://example.com/archive.zip"),
        )
        assertEquals(records, records(JSONObject(records.json().toString())))
    }

    @Test
    fun parsesHttpRangeHelpersAndDownloadCapabilities() {
        assertEquals("https://example.com/file.bin", resumableUrl("  https://example.com/file.bin "))
        assertNull(resumableUrl("blob:https://example.com/1234"))
        assertNull(rangeHeader(0L))
        assertEquals("bytes=1024-", rangeHeader(1024L))
        assertEquals(4096L, parseContentRangeTotal("bytes 1024-4095/4096"))
        assertNull(parseContentRangeTotal("bytes 1024-4095/*"))

        val download = Download("file.bin", "application/octet-stream", 4096L, Retention.Disk, "https://example.com/file.bin")
        assertTrue(download.canPause)
        assertFalse(download.canResume)
        assertFalse(download.canRetry)

        download.progress = Progress.Paused
        assertFalse(download.canPause)
        assertTrue(download.canResume)
        assertFalse(download.canRetry)

        download.progress = Progress.Failed
        assertTrue(download.canRetry)
        download.progress = Progress.Cancelled
        assertTrue(download.canRetry)
    }
}
