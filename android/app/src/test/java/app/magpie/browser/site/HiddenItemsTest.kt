package app.magpie.browser.site

import app.magpie.browser.favicon.Origin
import app.magpie.browser.storage.JsonFile
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File

class HiddenItemsTest {
    @get:Rule val folder = TemporaryFolder()
    private val origin = Origin("https://example.org")
    private val scope = CoroutineScope(Job().apply { cancel() })
    private fun store() = HiddenItems(JsonFile(File(folder.root, "hidden.json"), scope))

    @Test
    fun undoSurvivesReopeningWithoutAffectingOtherOrigins() {
        val other = Origin("https://example.org:8443")
        val persistent = store()
        assertTrue(persistent.hide(origin, "#offer"))
        assertFalse(persistent.hide(origin, "#offer"))
        assertTrue(persistent.hide(origin, "body>div:nth-of-type(2)>aside:nth-of-type(1)"))
        persistent.hide(other, "#offer")
        persistent.undo(origin, "#offer")
        persistent.flush()
        val reopened = store()
        assertEquals(listOf("body>div:nth-of-type(2)>aside:nth-of-type(1)"), reopened.at(origin))
        assertEquals(listOf("#offer"), reopened.at(other))
    }

    @Test
    fun resetSurvivesReopeningWithoutAffectingOtherOrigins() {
        val other = Origin("https://example.org:8443")
        val persistent = store()
        persistent.hide(origin, "#offer")
        persistent.hide(other, "#offer")
        persistent.reset(origin)
        persistent.flush()
        assertTrue(store().at(origin).isEmpty())
        assertEquals(listOf("#offer"), store().at(other))
    }

    @Test
    fun unsafeSelectorsCannotEnterFromAPageOrAnEditedFile() {
        val file = File(folder.root, "hidden.json")
        file.writeText("""{"https://example.org":["#safe","#x{}body","*","@import url(x)"]}""")
        val rules = store()
        assertEquals(listOf("#safe"), rules.at(origin))
        listOf("body", "#x,*", "#x{color:red}", "#x:has(*)", "#x>div:nth-of-type(0)", "#a".repeat(800)).forEach {
            assertFalse(rules.hide(origin, it))
        }
        val privateRules = HiddenItems()
        privateRules.hide(origin, "#temporary")
        assertEquals(listOf("#safe"), store().at(origin))
    }
    @Test
    fun pauseKeepsRulesAndDoesNotLeakToOtherOriginsOrPrivateTabs() {
        val other = Origin("https://example.org:8443")
        val persistent = store()
        val ephemeral = HiddenItems()
        persistent.hide(origin, "#offer")
        ephemeral.hide(origin, "#offer")
        persistent.hide(other, "#offer")
        persistent.pause(origin, true)
        persistent.flush()
        val reopened = store()
        assertFalse(reopened.active(origin))
        assertTrue(reopened.active(other))
        assertTrue(ephemeral.active(origin))
        reopened.pause(origin, false)
        assertTrue(reopened.active(origin))
        assertEquals(listOf("#offer"), reopened.at(origin))
        reopened.pause(origin, true)
        reopened.reset(origin)
        reopened.hide(origin, "#new")
        assertTrue(reopened.active(origin))
    }
}
