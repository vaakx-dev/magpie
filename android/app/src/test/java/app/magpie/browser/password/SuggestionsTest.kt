package app.magpie.browser.password

import org.junit.Assert.assertEquals
import org.junit.Test

class SuggestionsTest {
    private val login = Login("1", "Example", "sam", "hunter2", "", "https://example.com")

    @Test
    fun loginFieldSuggestsWhatTheVaultCanDo() {
        val shown = Lock.entries.associateWith { suggestions(it, listOf(login)) }
        assertEquals(
            mapOf(
                Lock.Unavailable to Suggestions.Hidden,
                Lock.SignedOut to Suggestions.Hidden,
                Lock.Challenged to Suggestions.Unlock,
                Lock.Locked to Suggestions.Unlock,
                Lock.Unlocked to Suggestions.Logins(listOf(login)),
            ),
            shown,
        )
    }

}
