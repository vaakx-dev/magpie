package app.magpie.browser.address

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.ui.text.TextRange
import app.magpie.browser.clipboard.pasteText
import app.magpie.browser.settings.Search
import app.magpie.browser.settings.SearchEngine
import org.junit.Assert.assertEquals
import org.junit.Test

class SearchDraftTest {
    @Test
    fun punctuationReplacesReversedRangeThenAdvancesBeforeSuffixAcrossEngineChange() {
        assertEquals(listOf(".", "/", "-", ".com"), QUICK_TOKENS)
        val field = TextFieldState("myOLDsite/path", TextRange(5, 2))
        val draft = SearchDraft(field, Search())
        draft.choose(SearchEngine.Bing)
        field.insert("-")
        assertEquals("my-site/path", field.text.toString())
        assertEquals(TextRange(3), field.selection)
        field.edit { selection = TextRange(7) }
        field.insert(".com")
        assertEquals("my-site.com/path", field.text.toString())
        assertEquals(TextRange(11), field.selection)
    }

    @Test
    fun pasteIgnoresUnavailableClipsAndReplacesOnlySelection() {
        val field = TextFieldState("a.old/z", TextRange(2, 5))
        field.insert(pasteText(true) { error("Sensitive text must not be read") })
        field.insert(pasteText(false) { " \n" })
        field.insert(pasteText(false) { null })
        assertEquals(TextRange(2, 5), field.selection)
        assertEquals("a.old/z", field.text.toString())
        field.insert(pasteText(false) { " example.org " })
        assertEquals("a.example.org/z", field.text.toString())
        assertEquals(TextRange(13), field.selection)
    }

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

    @Test
    fun multilinePasteNormalizesLineBreaksForQueriesAndWrappedUrls() {
        val field = TextFieldState()
        val draft = SearchDraft(field, Search(engine = SearchEngine.Google))
        field.insert(pasteText(false) { "  first line \r\n\n  second line\rthird  " })
        assertEquals("first line second line third", field.text.toString())
        assertEquals(TextRange(28), field.selection)
        assertEquals("https://www.google.com/search?q=first+line+second+line+third", draft.address())

        val wrapped = pasteText(false) { "https://example.org/\r\nvery/long\npath?q=1" }
        assertEquals("https://example.org/very/longpath?q=1", wrapped)
        assertEquals("https://example.org/very/longpath?q=1", draft.address(wrapped ?: ""))

        assertEquals("https://example.org read more", pasteText(false) { "https://example.org\nread more" })
        assertEquals("alpha beta gamma", pasteText(false) { "alpha\u2028beta\u2029gamma" })
    }
}
