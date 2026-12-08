package app.magpie.browser.browser

import org.junit.Assert.assertEquals
import org.junit.Test

class PrintTest {
    @Test
    fun cleansAndTruncatesPrintJobNames() {
        assertEquals("Magpie page", printJobName("   "))
        assertEquals("Quarterly Report", printJobName("  Quarterly\nReport  "))
        assertEquals("a".repeat(64), printJobName("a".repeat(100)))
    }
}
