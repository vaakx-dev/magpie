package app.magpie.browser.update

import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.io.IOException
import java.net.URI

class FetchTest {
    @get:Rule
    val temporary = TemporaryFolder()

    private val apk = "https://github.com/vaakx-dev/magpie/releases/download/v2.0.0/magpie-arm64-v8a.apk"

    private fun refused(url: String, sha256: String?): Pair<String?, File> {
        val folder = temporary.newFolder()
        val earlier = File(folder, "earlier.apk").apply { writeText("kept") }
        val failure = assertThrows(IOException::class.java) {
            fetch(Download("magpie-arm64-v8a.apk", url, 1024, sha256), folder) {}
        }
        return failure.message to earlier
    }

    @Test
    fun refusesReleasesWithoutAChecksumBeforeDownloading() {
        val (message, earlier) = refused(apk, sha256 = null)

        assertEquals("The release has no checksum for this download, so it wasn't installed", message)
        assertTrue(earlier.exists())
    }

    @Test
    fun refusesDownloadsOffGitHubOrOverPlainHttp() {
        listOf(
            "http://github.com/vaakx-dev/magpie/releases/download/v2.0.0/magpie.apk",
            "https://github.com.example.net/magpie.apk",
            "https://github.com:8443/magpie.apk",
            "https://someone@github.com/magpie.apk",
            "file:///sdcard/magpie.apk",
        ).forEach { url ->
            val (message, earlier) = refused(url, sha256 = "ab12")

            assertEquals(url, "The update isn't hosted on Magpie's GitHub releases, so it wasn't downloaded", message)
            assertTrue(url, earlier.exists())
        }
    }

    @Test
    fun followsRedirectsOnlyBetweenGitHubHosts() {
        val start = URI(apk)

        assertEquals(
            URI("https://release-assets.githubusercontent.com/github-production-release-asset/1?sig=x"),
            redirected(start, "https://release-assets.githubusercontent.com/github-production-release-asset/1?sig=x"),
        )
        assertEquals(URI("https://github.com/vaakx-dev/magpie/releases/download/v2.0.1/magpie.apk"), redirected(start, "../v2.0.1/magpie.apk"))
        listOf(
            "http://objects.githubusercontent.com/asset",
            "https://evil.example/asset",
            "//evil.example/asset",
            "https://objects.githubusercontent.com:444/asset",
            "not a url",
            null,
        ).forEach { location ->
            assertThrows(location.toString(), IOException::class.java) { redirected(start, location) }
        }
    }
}
