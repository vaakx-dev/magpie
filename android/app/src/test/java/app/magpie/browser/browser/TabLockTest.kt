package app.magpie.browser.browser

import app.magpie.browser.address.Incoming
import app.magpie.browser.address.incoming
import app.magpie.browser.menu.Command
import org.junit.Assert.*
import org.junit.Test

class TabLockTest {
    private val unlocked = TabLock.restore(null)

    @Test
    fun confinesNavigationUntilDeviceConfirmation() {
        val lock = unlocked.lock(8, null)
        assertTrue(lock.visible(8))
        assertFalse(lock.visible(9))
        assertEquals(listOf(Command.Back, Command.Forward, Command.Reload), Command.entries.filter(lock::allows))
        assertTrue(lock.deviceResult(false).active)
        assertTrue(lock.enter("0000", 0).active)
        val released = lock.deviceResult(true)
        assertTrue(released.visible(9))
        assertTrue(Command.entries.all(released::allows))
    }

    @Test
    fun sessionPinCannotBeReplacedOrBypassedWithDeviceResult() {
        for (invalid in listOf("", "123", "12345", "12a4", "１２３４")) assertFalse(unlocked.lock(4, invalid).active)
        val lock = unlocked.lock(4, "0123")
        assertTrue(lock.deviceResult(true).active)
        assertTrue(lock.lock(5, "9999").enter("9999", 0).active)
        assertTrue(lock.enter("123", 0).active)
        assertFalse(lock.enter("0123", 0).active)
    }

    @Test
    fun restartHidesRestoredTabsAndRetainsAuthentication() {
        val lock = TabLock.restore(unlocked.lock(7, "1357").token)
        assertFalse(lock.visible(7))
        assertFalse(lock.visible(0))
        var attempt = lock
        repeat(5) { attempt = attempt.enter("2468", 100) }
        assertTrue(attempt.enter("1357", 30_099).active)
        assertFalse(attempt.enter("1357", 30_100).active)
    }

    @Test
    fun externalRequestsAreDiscardedWhileLocked() {
        val requests = Incoming.Launch.entries + listOf(
            Incoming.Url("https://example.org"),
            Incoming.QuickSheet("https://example.org"),
            Incoming.Query("food"),
        )
        val lock = unlocked.lock(2, null)
        for (request in requests) {
            assertNull(lock.accepts(request))
            assertEquals(request, lock.deviceResult(true).accepts(request))
        }
    }

    @Test
    fun launcherAndWidgetActionsChooseSpaceAndInitialPanelWithoutTrustingExtras() {
        fun route(action: String): Pair<Boolean, Boolean>? {
            val request = incoming("app.magpie.browser.$action", "https://example.org", "shared", "selected")
                as? Incoming.Launch ?: return null
            return request.privately to request.typing
        }
        assertEquals(false to true, route("SEARCH"))
        assertEquals(true to true, route("PRIVATE_SEARCH"))
        assertEquals(false to false, route("NEW_TAB"))
        assertEquals(true to false, route("NEW_PRIVATE_TAB"))
        assertNull(route("UNKNOWN"))
    }
}
