package app.magpie.browser.space

import app.magpie.browser.settings.MemoryPreferences
import org.junit.Assert.assertEquals
import org.junit.Test

class SpacesTest {
    @Test
    fun corruptSavedSpacesFallBackToTheDefaultsAndAreKeptAside() {
        val preferences = MemoryPreferences()
        preferences.edit().putString("spaces", "[{\"id\": ").commit()
        val spaces = Spaces(preferences)
        assertEquals(listOf("Personal", "Work"), spaces.saved.map { it.name })
        assertEquals("[{\"id\": ", preferences.getString("spaces.corrupt", null))
        spaces.add("Travel", null)
        assertEquals(listOf("Personal", "Work", "Travel"), Spaces(preferences).saved.map { it.name })
    }
}
