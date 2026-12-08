package app.magpie.browser.browser

import org.junit.Assert.assertEquals
import org.junit.Test

class PlacementTest {
    private fun opened(tabs: List<String>, selected: String?): List<String> =
        tabs.toMutableList().apply { insertAfter(selected, "new") }

    @Test
    fun opensRightAfterTheSelectedTabAndAtTheEndWhenTheLastIsSelected() {
        val tabs = listOf("a", "b", "c")
        assertEquals(listOf("a", "new", "b", "c"), opened(tabs, "a"))
        assertEquals(listOf("a", "b", "new", "c"), opened(tabs, "b"))
        assertEquals(listOf("a", "b", "c", "new"), opened(tabs, "c"))
    }

    @Test
    fun appendsWhenNothingIsSelected() {
        assertEquals(listOf("new"), opened(emptyList(), null))
        assertEquals(listOf("a", "new"), opened(listOf("a"), null))
    }

    @Test
    fun opensBesideTheSelectedTabOfItsOwnSpaceInTheSharedList() {
        val tabs = listOf("work 1", "private 1", "work 2", "private 2")
        assertEquals(listOf("work 1", "private 1", "new", "work 2", "private 2"), opened(tabs, "private 1"))
    }

    @Test
    fun closingSeveralTabsSelectsTheNearestSurvivorBeforeTheSelectedOneThenAfterIt() {
        val tabs = listOf("a", "b", "c", "d", "e")
        assertEquals("a", successor(tabs, "c", setOf("a", "e")))
        assertEquals("d", successor(tabs, "a", setOf("d", "e")))
        assertEquals(null, successor(tabs, "c", emptySet()))
    }

    @Test
    fun fallsBackToFirstSurvivorWhenLostTabIsAbsentFromSiblings() {
        val tabs = listOf("a", "b", "c")
        assertEquals("b", successor(tabs, "missing", setOf("b", "c")))
        assertEquals(null, successor(tabs, "missing", emptySet()))
    }
}
