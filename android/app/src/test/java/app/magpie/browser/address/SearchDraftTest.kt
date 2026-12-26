package app.magpie.browser.address

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.ui.text.TextRange
import app.magpie.browser.settings.Search
import app.magpie.browser.settings.SearchEngine
import org.junit.Assert.assertEquals
import org.junit.Test

class SearchDraftTest {
    @Test
    fun switchingEnginesKeepsTextSelectionAndCustomTemplateForTheCurrentSearch() {
        val field = TextFieldState("tea & coffee", TextRange(2, 5))
        val draft = SearchDraft(field, Search(custom = "https://lookup.example/?q=%s"))
        draft.choose(SearchEngine.Google)
        assertEquals("https://www.google.com/search?q=tea+%26+coffee", draft.address())
        draft.choose(SearchEngine.Custom)
        assertEquals("https://lookup.example/?q=tea+%26+coffee", draft.address())
        assertEquals("tea & coffee", field.text.toString())
        assertEquals(TextRange(2, 5), field.selection)
        assertEquals("https://example.org", draft.address("example.org"))
    }
}
