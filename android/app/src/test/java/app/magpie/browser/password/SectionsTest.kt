package app.magpie.browser.password

import org.junit.Assert.assertEquals
import org.junit.Test

class SectionsTest {
    private val work = Login("1", "GitHub", "sam@work.example", "a", "", "https://github.com")
    private val personal = Login("2", "GitHub (Personal)", "sam", "b", "", "https://github.com")
    private val mail = Login("3", "Mail", "sam@mail.example", "c", "", "https://mail.example")

    @Test
    fun siteMatchesComeFirstAndFillWhileTheRestOpen() {
        val sections = sections(Listing("github.com", listOf(work, personal), listOf(work, personal, mail), query = ""))
        assertEquals(
            listOf(
                Section("For github.com", listOf(work, personal), Tap.Fill),
                Section("All logins", listOf(mail), Tap.Open),
            ),
            sections,
        )
    }

    @Test
    fun searchNarrowsBothSectionsAndSearchedLoginsFill() {
        val sections = sections(Listing("github.com", listOf(work, personal), listOf(personal, mail), query = "sam"))
        assertEquals(
            listOf(
                Section("For github.com", listOf(personal), Tap.Fill),
                Section("Other results", listOf(mail), Tap.Fill),
            ),
            sections,
        )
    }

    @Test
    fun withoutAPageEverythingOpens() {
        val sections = sections(Listing(null, emptyList(), listOf(work, mail), query = "a"))
        assertEquals(listOf(Section("Other results", listOf(work, mail), Tap.Open)), sections)
    }
}
