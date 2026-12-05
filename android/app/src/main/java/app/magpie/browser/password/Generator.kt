package app.magpie.browser.password

import android.content.Context
import java.security.SecureRandom
import kotlin.random.Random
import kotlin.random.asKotlinRandom

enum class Style(val label: String) { Password("Password"), Passphrase("Passphrase") }

enum class Characters(val label: String, val pool: String) {
    Upper("A-Z", "ABCDEFGHJKLMNPQRSTUVWXYZ"),
    Lower("a-z", "abcdefghijkmnopqrstuvwxyz"),
    Digits("0-9", "23456789"),
    Symbols("!@#$", "!@#$%^&*-_=+"),
}

data class Recipe(
    val style: Style = Style.Password,
    val length: Int = DEFAULT_LENGTH,
    val characters: Set<Characters> = Characters.entries.toSet(),
    val words: Int = DEFAULT_WORDS,
    val capitalize: Boolean = true,
    val number: Boolean = true,
) {
    fun toggled(set: Characters): Recipe {
        val toggled = if (set in characters) characters - set else characters + set
        return if (toggled.isEmpty()) this else copy(characters = toggled)
    }
}

val LENGTHS = 8..64
val WORD_COUNTS = 3..10
private const val DEFAULT_LENGTH = 20
private const val DEFAULT_WORDS = 4
private const val SEPARATOR = "-"
private const val DIGITS = "0123456789"
private const val WORDLIST = "eff_large_wordlist.txt"

private fun String.pick(random: Random): Char = this[random.nextInt(length)]

private fun password(recipe: Recipe, random: Random): String {
    val sets = recipe.characters.sortedBy(Characters::ordinal)
    val pool = sets.joinToString("") { it.pool }
    val required = sets.map { it.pool.pick(random) }
    val rest = List(recipe.length - required.size) { pool.pick(random) }
    return (required + rest).shuffled(random).joinToString("")
}

private fun passphrase(recipe: Recipe, words: List<String>, random: Random): String {
    val picked = List(recipe.words) { words[random.nextInt(words.size)] }
    val cased = if (recipe.capitalize) picked.map { it.replaceFirstChar(Char::uppercaseChar) } else picked
    if (!recipe.number) return cased.joinToString(SEPARATOR)
    val numbered = random.nextInt(cased.size)
    return cased.mapIndexed { index, word -> if (index == numbered) word + DIGITS.pick(random) else word }.joinToString(SEPARATOR)
}

fun generate(recipe: Recipe, words: List<String>, random: Random): String = when (recipe.style) {
    Style.Password -> password(recipe, random)
    Style.Passphrase -> passphrase(recipe, words, random)
}

class Generator(private val context: Context) {
    private val words by lazy { context.assets.open(WORDLIST).bufferedReader().use { it.readLines() } }
    private val random = SecureRandom().asKotlinRandom()

    fun generate(recipe: Recipe): String = generate(recipe, words, random)
}
