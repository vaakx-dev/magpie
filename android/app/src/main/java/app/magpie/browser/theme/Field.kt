package app.magpie.browser.theme

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.KeyboardActionHandler
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.TextObfuscationMode
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Visibility
import androidx.compose.material.icons.outlined.VisibilityOff
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SecureTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldColors
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp

private val FIELD_PADDING = Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 4.dp)

@Composable
private fun colors(): TextFieldColors = TextFieldDefaults.colors(
    focusedContainerColor = MaterialTheme.colorScheme.surfaceVariant,
    unfocusedContainerColor = MaterialTheme.colorScheme.surfaceVariant,
    focusedIndicatorColor = Color.Transparent,
    unfocusedIndicatorColor = Color.Transparent,
    focusedLabelColor = MaterialTheme.colorScheme.onSurfaceVariant,
    cursorColor = MaterialTheme.colorScheme.onSurface,
)

@Composable
fun Field(
    state: TextFieldState,
    label: String?,
    modifier: Modifier = Modifier,
    keyboard: KeyboardType = KeyboardType.Text,
    lineLimits: TextFieldLineLimits = TextFieldLineLimits.SingleLine,
    onDone: (() -> Unit)? = null,
) {
    TextField(
        state = state,
        label = label?.let { { Text(it) } },
        lineLimits = lineLimits,
        shape = CONTROL_SHAPE,
        keyboardOptions = KeyboardOptions(
            keyboardType = keyboard,
            imeAction = if (onDone == null) ImeAction.Default else ImeAction.Done,
            autoCorrectEnabled = false,
        ),
        onKeyboardAction = onDone?.let { done -> KeyboardActionHandler { done() } },
        colors = colors(),
        modifier = FIELD_PADDING.then(modifier),
    )
}

@Composable
fun SecretField(state: TextFieldState, label: String, modifier: Modifier = Modifier, onDone: (() -> Unit)? = null) {
    var revealed by remember { mutableStateOf(false) }
    SecureTextField(
        state = state,
        label = { Text(label) },
        textObfuscationMode = if (revealed) TextObfuscationMode.Visible else TextObfuscationMode.RevealLastTyped,
        trailingIcon = {
            IconAction(
                if (revealed) Icons.Outlined.VisibilityOff else Icons.Outlined.Visibility,
                if (revealed) "Hide password" else "Show password",
                onClick = { revealed = !revealed },
            )
        },
        shape = CONTROL_SHAPE,
        colors = colors(),
        keyboardOptions = KeyboardOptions(
            keyboardType = KeyboardType.Password,
            imeAction = if (onDone == null) ImeAction.Default else ImeAction.Done,
            autoCorrectEnabled = false,
        ),
        onKeyboardAction = onDone?.let { done -> KeyboardActionHandler { done() } },
        modifier = FIELD_PADDING.then(modifier),
    )
}

@Composable
fun <T> Choices(options: List<T>, selected: T, label: (T) -> String, onSelect: (T) -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(
        Modifier.fillMaxWidth()
            .padding(horizontal = CARD_MARGIN, vertical = 6.dp)
            .clip(CONTROL_SHAPE)
            .background(colors.surfaceVariant)
            .border(HAIRLINE, colors.outlineVariant, CONTROL_SHAPE)
            .padding(3.dp),
        horizontalArrangement = Arrangement.spacedBy(3.dp),
    ) {
        options.forEach { option ->
            val chosen = option == selected
            Box(
                Modifier.weight(1f)
                    .clip(INNER_SHAPE)
                    .background(if (chosen) colors.selectedSurface else Color.Transparent)
                    .clickable { onSelect(option) }
                    .padding(vertical = 10.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    label(option),
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = if (chosen) FontWeight.SemiBold else FontWeight.Medium,
                    color = if (chosen) colors.onSurface else colors.onSurfaceVariant,
                )
            }
        }
    }
}
