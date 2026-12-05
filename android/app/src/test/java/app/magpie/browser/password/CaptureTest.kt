package app.magpie.browser.password

import org.junit.Assert.assertEquals
import org.junit.Test

class CaptureTest {
    private val page = "https://example.com/login"
    private val known = Login("1", "Example", "sam", "hunter2", "", "https://example.com")

    @Test
    fun newUsernameOffersToSave() {
        val submission = Submission(page, "alex", "s3cret")
        assertEquals(Change.Save(submission), change(submission, listOf(known)))
    }

    @Test
    fun changedPasswordOffersToUpdateTheMatchingLogin() {
        val submission = Submission(page, "sam", "n3w-pass")
        assertEquals(Change.Update(known, submission), change(submission, listOf(known)))
    }

    @Test
    fun unchangedOrEmptyPasswordsAskNothing() {
        assertEquals(null, change(Submission(page, "sam", "hunter2"), listOf(known)))
        assertEquals(null, change(Submission(page, "sam", ""), listOf(known)))
    }
}
