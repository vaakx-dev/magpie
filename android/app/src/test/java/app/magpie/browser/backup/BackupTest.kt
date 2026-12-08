package app.magpie.browser.backup

import app.magpie.browser.favorite.Favorite
import app.magpie.browser.settings.Preference
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import org.junit.Assert.assertEquals
import org.junit.Test

class BackupTest {
    private val backup = Backup(
        settings = mapOf(
            "theme" to Preference.Text("Dark"),
            "custom_search" to Preference.Text("https://search.example.org/?q=%s"),
            "ad_block" to Preference.Switch(false),
            "paused_sites" to Preference.Texts(setOf("news.example", "shop.example")),
        ),
        spaces = listOf(
            Space("personal", "Personal", Profile.Named("personal", "Personal")),
            Space("garden", "Garden club", Profile.Named("personal", "Personal")),
        ),
        favorites = listOf(Favorite("https://example.com/", "Example \"quoted\" ✓")),
    )

    private fun problem(text: String): String = (parse(text) as Parsed.Invalid).problem

    @Test
    fun exportsAndImportsTheSameBackup() {
        assertEquals(Parsed.Valid(backup), parse(backup.json()))
        assertEquals(Parsed.Valid(backup), parse("\uFEFF" + backup.json()))
    }

    @Test
    fun explainsFilesItCannotRestore() {
        assertEquals("This file isn't a Magpie backup.", problem("not json"))
        assertEquals("This file isn't a Magpie backup.", problem("""{"app":"other","format":1}"""))
        assertEquals(
            "This backup is from a newer Magpie (format 9). Update Magpie to restore it.",
            problem(backup.json().replace("\"format\": 2", "\"format\": 9")),
        )
        assertEquals(
            "This backup is from Magpie for desktop. Restore it there; Android can't read desktop settings.",
            problem("""{"app":"magpie","format":1,"settings":"theme = 'dark'","sponsorblock":"","session":{}}"""),
        )
        assertEquals(
            "This backup is damaged: setting theme has an unexpected value",
            problem("""{"app":"magpie","format":1,"platform":"android","settings":{"theme":3},"spaces":[],"favorites":[]}"""),
        )
    }

    @Test
    fun importsUnifiedV2DesktopBackup() {
        val desktopV2 = """
            {
              "app": "magpie",
              "format": 2,
              "platform": "desktop",
              "settings": {
                "theme": "Dark",
                "search_engine": "DuckDuckGo",
                "shield_enabled": true,
                "https_only": true,
                "paused_sites": ["example.org"]
              },
              "custom_filters": {
                "rules": ["||ads.example^"],
                "subscriptions": []
              },
              "spaces": [
                { "id": "work", "name": "Work", "profile": "work" }
              ],
              "bookmarks": [
                {
                  "kind": "folder",
                  "title": "Dev",
                  "items": [
                    { "kind": "link", "title": "Rust", "url": "https://www.rust-lang.org" }
                  ]
                }
              ]
            }
        """.trimIndent()
        val parsed = parse(desktopV2) as Parsed.Valid
        assertEquals(Preference.Text("Dark"), parsed.backup.settings["theme"])
        assertEquals(Preference.Switch(true), parsed.backup.settings["https_only"])
        assertEquals(Preference.Text("||ads.example^"), parsed.backup.settings["custom_shield_rules"])
        assertEquals(listOf("Work"), parsed.backup.spaces.map(Space::name))
        assertEquals(listOf(Favorite("https://www.rust-lang.org", "Rust", "Dev")), parsed.backup.favorites)
    }
}
