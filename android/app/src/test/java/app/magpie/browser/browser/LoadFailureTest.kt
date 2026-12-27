package app.magpie.browser.browser

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.mozilla.geckoview.WebRequestError

class LoadFailureTest {
    @Test
    fun retryUsesFailedTargetAndBackRestoresLastCommittedDocument() {
        val location = TabLocation()
        location.startLoad("https://missing.example.org")
        assertFalse(location.cancelLoad())
        location.onLocationChange("https://example.org/article")
        location.startLoad("https://example.org/link")
        location.startLoad("https://missing.example.org/redirect")
        assertEquals("https://missing.example.org/redirect", location.reloadTarget())
        assertTrue(location.cancelLoad())
        assertEquals("https://example.org/article", location.current)
        assertEquals(null, location.reloadTarget())
    }

    @Test
    fun onlyHttpsOnlyFailuresCanOfferAnException() {
        val cases = mapOf(
            WebRequestError.ERROR_OFFLINE to Failure.Offline,
            WebRequestError.ERROR_UNKNOWN_HOST to Failure.Dns,
            WebRequestError.ERROR_SECURITY_SSL to Failure.Tls,
            WebRequestError.ERROR_SECURITY_BAD_CERT to Failure.Tls,
            WebRequestError.ERROR_BAD_HSTS_CERT to Failure.Tls,
            WebRequestError.ERROR_SAFEBROWSING_PHISHING_URI to Failure.Other,
        )
        cases.forEach { (code, expected) ->
            val failure = LoadFailure("https://example.org/page", classify(code))
            assertEquals(expected, failure.reason)
            assertFalse(failure.canProceed)
        }
        val upgrade = classify(WebRequestError.ERROR_HTTPS_ONLY)
        assertTrue(LoadFailure("http://example.org:8080/page", upgrade).canProceed)
        listOf("file:///page", "https://user@example.org", "http:/bad", "data:text/plain,hello").forEach {
            assertFalse(LoadFailure(it, upgrade).canProceed)
        }
    }
}
