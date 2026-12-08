package app.magpie.browser.theme

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp

private val CHIP_HEIGHT = 34.dp
private val TOGGLE_CHIP_HEIGHT = 32.dp
private val ICON_ACTION_SIZE = 40.dp
private val ICON_ACTION_GLYPH = 18.dp

@Composable
fun SolidButton(label: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Button(
        onClick = onClick,
        modifier = modifier,
        enabled = enabled,
        shape = CONTROL_SHAPE,
        colors = ButtonDefaults.buttonColors(
            containerColor = colors.onSurface,
            contentColor = tokens.onInk,
            disabledContainerColor = colors.surfaceVariant,
            disabledContentColor = colors.outline,
        ),
        elevation = null,
    ) { Text(label) }
}

@Composable
fun TonalButton(label: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Button(
        onClick = onClick,
        modifier = modifier,
        enabled = enabled,
        shape = CONTROL_SHAPE,
        border = BorderStroke(HAIRLINE, tokens.hairline),
        colors = ButtonDefaults.buttonColors(
            containerColor = colors.surfaceVariant,
            contentColor = colors.onSurface,
            disabledContainerColor = colors.surface,
            disabledContentColor = colors.outline,
        ),
        elevation = null,
    ) { Text(label) }
}

@Composable
fun TextAction(label: String, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true) {
    TextButton(
        onClick = onClick,
        modifier = modifier,
        enabled = enabled,
        shape = CONTROL_SHAPE,
        colors = ButtonDefaults.textButtonColors(contentColor = MaterialTheme.colorScheme.onSurface),
    ) { Text(label) }
}

@Composable
fun IconAction(
    icon: ImageVector,
    description: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tint: Color = MaterialTheme.colorScheme.onSurfaceVariant,
) {
    IconButton(onClick = onClick, modifier = modifier.size(ICON_ACTION_SIZE), shape = INNER_SHAPE) {
        Icon(icon, description, modifier = Modifier.size(ICON_ACTION_GLYPH), tint = tint)
    }
}

enum class Emphasis { Primary, Plain }

@Composable
fun Chip(label: String, emphasis: Emphasis, onClick: () -> Unit, icon: ImageVector? = null) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    val primary = emphasis == Emphasis.Primary
    val content = if (primary) tokens.onInk else colors.onSurface
    Row(
        Modifier.height(CHIP_HEIGHT)
            .clip(CONTROL_SHAPE)
            .background(if (primary) colors.onSurface else colors.surfaceVariant)
            .border(HAIRLINE, if (primary) Color.Transparent else tokens.hairline, CONTROL_SHAPE)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        icon?.let { Icon(it, contentDescription = null, tint = content, modifier = Modifier.size(16.dp)) }
        Text(label, color = content, maxLines = 1, style = MaterialTheme.typography.labelLarge)
    }
}

@Composable
fun ToggleChip(label: String, on: Boolean, onToggle: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Box(
        Modifier.height(TOGGLE_CHIP_HEIGHT)
            .clip(CONTROL_SHAPE)
            .background(if (on) colors.onSurface else colors.surfaceVariant)
            .border(HAIRLINE, if (on) Color.Transparent else tokens.hairline, CONTROL_SHAPE)
            .toggleable(value = on, role = Role.Checkbox, onValueChange = { onToggle() })
            .padding(horizontal = 12.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, color = if (on) tokens.onInk else colors.onSurfaceVariant, style = MaterialTheme.typography.labelLarge)
    }
}
