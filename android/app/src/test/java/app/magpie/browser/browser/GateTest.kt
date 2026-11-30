package app.magpie.browser.browser

import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test

private const val TIMEOUT_MS = 1500L

@OptIn(ExperimentalCoroutinesApi::class)
class GateTest {
    @Test
    fun waitingActionsRunInOrderOnceOpenAndLaterOnesRunAtOnce() {
        val gate = Gate()
        val woken = mutableListOf<String>()
        gate.then { woken += "restored" }
        gate.then { woken += "titled" }
        assertEquals(emptyList<String>(), woken)

        gate.open()
        assertEquals(listOf("restored", "titled"), woken)

        gate.then { woken += "switched" }
        gate.open()
        assertEquals(listOf("restored", "titled", "switched"), woken)
    }

    @Test
    fun restoredTabWakesAfterTheTimeoutWhenTheExtensionNeverAnswers() = runTest {
        val gate = Gate()
        gate.openWithin(backgroundScope, TIMEOUT_MS)
        val woken = mutableListOf<String>()
        gate.then { woken += "restored" }

        advanceTimeBy(TIMEOUT_MS - 1)
        runCurrent()
        assertEquals(emptyList<String>(), woken)

        advanceTimeBy(1)
        runCurrent()
        assertEquals(listOf("restored"), woken)
    }
}
