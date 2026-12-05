package app.magpie.browser.password

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Chip
import app.magpie.browser.theme.Choices
import app.magpie.browser.theme.Emphasis
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.ToggleChip
import kotlin.math.roundToInt

private val SLIDER_WIDTH = 180.dp

@Composable
private fun Preview(value: String, onRegenerate: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(
        Modifier.fillMaxWidth()
            .padding(horizontal = GUTTER, vertical = 8.dp)
            .clip(CONTROL_SHAPE)
            .background(colors.surfaceVariant)
            .border(HAIRLINE, colors.outlineVariant, CONTROL_SHAPE)
            .padding(start = 14.dp, end = 4.dp, top = 6.dp, bottom = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(value, Modifier.weight(1f), fontFamily = FontFamily.Monospace, style = MaterialTheme.typography.bodyLarge)
        IconAction(Icons.Outlined.Refresh, "Regenerate", onClick = onRegenerate)
    }
}

@Composable
private fun Amount(label: String, value: Int, range: IntRange, onChange: (Int) -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(Modifier.fillMaxWidth().padding(horizontal = GUTTER), verticalAlignment = Alignment.CenterVertically) {
        Text(label, Modifier.weight(1f), style = MaterialTheme.typography.bodyMedium)
        Text(value.toString(), Modifier.padding(end = 12.dp), fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold)
        Slider(
            value = value.toFloat(),
            onValueChange = { onChange(it.roundToInt()) },
            valueRange = range.first.toFloat()..range.last.toFloat(),
            colors = SliderDefaults.colors(
                thumbColor = colors.onSurface,
                activeTrackColor = colors.onSurface,
                inactiveTrackColor = colors.outlineVariant,
            ),
            modifier = Modifier.width(SLIDER_WIDTH),
        )
    }
}

@Composable
private fun Options(content: @Composable () -> Unit) {
    FlowRow(
        Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) { content() }
}

@Composable
fun GeneratorPanel(browser: Browser, onBack: () -> Unit, onUse: (String) -> Unit) {
    val settings = browser.settings
    val recipe = settings.generator
    var round by remember { mutableIntStateOf(0) }
    val value = remember(recipe, round) { browser.autofill.generate() }
    Header("Password generator", "Strong, unique credentials", leading = { Back(onBack) })
    Choices(Style.entries, recipe.style, Style::label) { settings.generator = recipe.copy(style = it) }
    Preview(value, onRegenerate = { round++ })
    when (recipe.style) {
        Style.Password -> {
            Amount("Length", recipe.length, LENGTHS) { settings.generator = recipe.copy(length = it) }
            Options { Characters.entries.forEach { set -> ToggleChip(set.label, set in recipe.characters) { settings.generator = recipe.toggled(set) } } }
        }
        Style.Passphrase -> {
            Amount("Words", recipe.words, WORD_COUNTS) { settings.generator = recipe.copy(words = it) }
            Options {
                ToggleChip("Capitalize", recipe.capitalize) { settings.generator = recipe.copy(capitalize = !recipe.capitalize) }
                ToggleChip("Include number", recipe.number) { settings.generator = recipe.copy(number = !recipe.number) }
            }
        }
    }
    Row(
        Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Chip("Copy", Emphasis.Plain, { browser.autofill.copy("Password", value) }, Icons.Outlined.ContentCopy)
        SolidButton("Use in new login", { onUse(value) }, Modifier.weight(1f))
    }
}
