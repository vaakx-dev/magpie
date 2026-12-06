package app.magpie.browser.report

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.nio.file.Files
import java.util.zip.ZipFile

class PackageTest {
    @Test
    fun reportZipContainsNoteScreenshotAndCleansPreviousReports() {
        val dir = Files.createTempDirectory("magpie-report-test").toFile()
        try {
            val stale = File(dir, "magpie-report-20250101-000000.zip").apply { writeText("old") }
            val unrelated = File(dir, "keep.txt").apply { writeText("keep") }
            val diagnostics = Diagnostics(
                appVersion = "0.1.2 (3)",
                buildSha = "abc1234",
                androidVersion = "15",
                apiLevel = 35,
                deviceModel = "Pixel 9",
                screenResolution = "1080x2424",
            )
            val text = formatReportText("Page froze on scroll", "2026-12-07T01:00:00Z", diagnostics)
            val png = byteArrayOf(1, 2, 3, 4)

            val zipFile = writeReportZip(dir, "20261207-010000", text, png)

            assertFalse(stale.exists())
            assertTrue(unrelated.exists())
            assertTrue(zipFile.exists())

            ZipFile(zipFile).use { zip ->
                val reportEntry = zip.getEntry("report.txt")
                val screenshotEntry = zip.getEntry("screenshot.png")
                val reportBody = zip.getInputStream(reportEntry).readBytes().toString(Charsets.UTF_8)
                assertTrue(reportBody.contains("Page froze on scroll"))
                assertTrue(reportBody.contains("0.1.2 (3) (abc1234)"))
                assertTrue(reportBody.contains("Android: 15 (API 35)"))
                assertTrue(reportBody.contains("Pixel 9"))
                assertTrue(reportBody.contains("1080x2424"))
                assertArrayEquals(png, zip.getInputStream(screenshotEntry).readBytes())
            }
        } finally {
            dir.deleteRecursively()
        }
    }

    @Test
    fun reportWithoutDiagnosticsOrScreenshotOmitsBoth() {
        val dir = Files.createTempDirectory("magpie-report-minimal").toFile()
        try {
            val text = formatReportText("   ", "2026-12-07T01:00:00Z", diagnostics = null)
            val zipFile = writeReportZip(dir, "20261207-010000", text, screenshotPng = null)

            ZipFile(zipFile).use { zip ->
                assertEquals(null, zip.getEntry("screenshot.png"))
                val body = zip.getInputStream(zip.getEntry("report.txt")).readBytes().toString(Charsets.UTF_8)
                assertTrue(body.contains("(No description provided)"))
                assertFalse(body.contains("Diagnostics:"))
            }
        } finally {
            dir.deleteRecursively()
        }
    }
}
