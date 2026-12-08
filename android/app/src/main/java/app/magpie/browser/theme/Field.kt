package app.magpie.browser.theme

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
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
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp

private val FIELD_PADDING = Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 4.dp)

@Composable
private fun fieldColors(): TextFieldColors {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    return TextFieldDefaults.colors(
        focusedContainerColor = tokens.raisedFocus,
        unfocusedContainerColor = colors.surfaceVariant,
        focusedIndicatorColor = Color.Transparent,
        unfocusedIndicatorColor = Color.Transparent,
        focusedLabelColor = colors.onSurfaceVariant,
        unfocusedLabelColor = colors.onSurfaceVariant,
        focusedTextColor = colors.onSurface,
        unfocusedTextColor = colors.onSurface,
        cursorColor = colors.onSurface,
    )
}

@Composable
fun Field(
    state: TextFieldState,
    label: String?,
    modifier: Modifier = Modifier,
    keyboard: KeyboardType = KeyboardType.Text,
    lineLimits: TextFieldLineLimits = TextFieldLineLimits.SingleLine,
    onDone: (() -> Unit)? = null,
) {
    val tokens = LocalUiTokens.current
    var focused by remember { mutableStateOf(false) }
    val borderColor by animateColorAsState(
        targetValue = if (focused) tokens.indicator else tokens.hairline,
        animationSpec = tween(TRANSITION_MS),
        label = "fieldBorder",
    )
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
        colors = fieldColors(),
        modifier = FIELD_PADDING
            .then(modifier)
            .onFocusChanged { focused = it.isFocused }
            .border(HAIRLINE, borderColor, CONTROL_SHAPE),
    )
}

@Composable
fun SecretField(state: TextFieldState, label: String, modifier: Modifier = Modifier, onDone: (() -> Unit)? = null) {
    val tokens = LocalUiTokens.current
    var revealed by remember { mutableStateOf(false) }
    var focused by remember { mutableStateOf(false) }
    val borderColor by animateColorAsState(
        targetValue = if (focused) tokens.indicator else tokens.hairline,
        animationSpec = tween(TRANSITION_MS),
        label = "secretFieldBorder",
    )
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
        colors = fieldColors(),
        keyboardOptions = KeyboardOptions(
            keyboardType = KeyboardType.Password,
            imeAction = if (onDone == null) ImeAction.Default else ImeAction.Done,
            autoCorrectEnabled = false,
        ),
        onKeyboardAction = onDone?.let { done -> KeyboardActionHandler { done() } },
        modifier = FIELD_PADDING
            .then(modifier)
            .onFocusChanged { focused = it.isFocused }
            .border(HAIRLINE, borderColor, CONTROL_SHAPE),
    )
}

@Composable
fun <T> Choices(options: List<T>, selected: T, label: (T) -> String, onSelect: (T) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Row(
        Modifier.fillMaxWidth()
            .padding(horizontal = CARD_MARGIN, vertical = 6.dp)
            .clip(CONTROL_SHAPE)
            .background(colors.surfaceVariant)
            .border(HAIRLINE, tokens.hairline, CONTROL_SHAPE)
            .padding(2.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        options.forEach { option ->
            val chosen = option == selected
            Box(
                Modifier.weight(1f)
                    .then(if (chosen) Modifier.shadow(1.dp, INNER_SHAPE) else Modifier)
                    .clip(INNER_SHAPE)
                    .background(if (chosen) colors.selectedSurface else Color.Transparent)
                    .clickable { onSelect(option) }
                    .padding(vertical = 8.dp),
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
