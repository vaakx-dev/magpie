package app.magpie.browser.password

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.random.Random

class GeneratorTest {
    private val words = listOf("harbor", "cedar", "quartz", "velvet", "compass")

    @Test
    fun passwordsHaveTheLengthAndEveryChosenCharacterSetAndNothingElse() {
        val recipe = Recipe(length = 12, characters = setOf(Characters.Lower, Characters.Digits, Characters.Symbols))
        val allowed = recipe.characters.joinToString("") { it.pool }.toSet()
        repeat(200) { seed ->
            val password = generate(recipe, words, Random(seed))
            assertEquals(12, password.length)
            assertTrue(password.all { it in allowed })
            recipe.characters.forEach { set -> assertTrue("$password lacks ${set.label}", password.any { it in set.pool }) }
        }
    }

    @Test
    fun theLastCharacterSetCannotBeTurnedOff() {
        val onlyDigits = Recipe(characters = setOf(Characters.Digits))
        assertEquals(onlyDigits, onlyDigits.toggled(Characters.Digits))
        assertEquals(setOf(Characters.Digits, Characters.Upper), onlyDigits.toggled(Characters.Upper).characters)
    }

    @Test
    fun passphrasesJoinCapitalizedWordsAndAddOneDigit() {
        val recipe = Recipe(style = Style.Passphrase, words = 4, capitalize = true, number = true)
        repeat(50) { seed ->
            val parts = generate(recipe, words, Random(seed)).split("-")
            assertEquals(4, parts.size)
            assertEquals(1, parts.sumOf { part -> part.count(Char::isDigit) })
            parts.map { it.trimEnd(Char::isDigit) }.forEach { word ->
                assertTrue(word.lowercase() in words)
                assertTrue(word.first().isUpperCase())
            }
        }
    }

    @Test
    fun plainPassphrasesAreLowercaseWordsOnly() {
        val passphrase = generate(Recipe(style = Style.Passphrase, words = 3, capitalize = false, number = false), words, Random(7))
        assertTrue(passphrase.split("-").all { it in words })
    }
}
