package app.magpie.browser.address

import app.magpie.browser.settings.SearchEngine
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AutocompleteTest {
    @Test
    fun privateModeAlwaysSuppressesAutocomplete() = runTest {
        assertFalse(shouldFetchAutocomplete("weather", privateMode = true, enabled = true, engine = SearchEngine.DuckDuckGo))
        assertEquals(emptyList<String>(), fetchAutocomplete("weather", SearchEngine.DuckDuckGo, privateMode = true, enabled = true))
    }

    @Test
    fun disabledSettingAndAddressesSuppressAutocomplete() {
        assertFalse(shouldFetchAutocomplete("weather", privateMode = false, enabled = false, engine = SearchEngine.Google))
        assertFalse(shouldFetchAutocomplete("example.com", privateMode = false, enabled = true, engine = SearchEngine.Google))
        assertFalse(shouldFetchAutocomplete("a", privateMode = false, enabled = true, engine = SearchEngine.Brave))
        assertFalse(shouldFetchAutocomplete("weather", privateMode = false, enabled = true, engine = SearchEngine.Custom))
        assertTrue(shouldFetchAutocomplete("weather", privateMode = false, enabled = true, engine = SearchEngine.Bing))
    }

    @Test
    fun parsesOpenSearchAndPhraseJsonResponses() {
        val openSearch = """["magpie",["magpie bird","magpie browser","Magpie Bird",""]]"""
        val phrases = """[{"phrase":"magpie nest"},{"phrase":"magpie call"}]"""

        assertEquals(listOf("magpie bird", "magpie browser"), parseAutocomplete(openSearch))
        assertEquals(listOf("magpie nest", "magpie call"), parseAutocomplete(phrases))
        assertEquals(emptyList<String>(), parseAutocomplete("not json"))
    }
}
