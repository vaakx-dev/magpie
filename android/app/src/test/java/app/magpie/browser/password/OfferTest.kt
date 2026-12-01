package app.magpie.browser.password

import org.junit.Assert.assertEquals
import org.junit.Test

class OfferTest {
    private val login = Login("1", "Example", "sam", "hunter2", "")

    @Test
    fun loginFieldOffersTheVaultOnlyWhenItCanHelp() {
        val offered = Lock.entries.associateWith { worthOffering(it, emptyList()) to worthOffering(it, listOf(login)) }
        assertEquals(
            mapOf(
                Lock.Unavailable to (false to false),
                Lock.SignedOut to (false to false),
                Lock.Challenged to (true to true),
                Lock.Locked to (true to true),
                Lock.Unlocked to (false to true),
            ),
            offered,
        )
    }
}
