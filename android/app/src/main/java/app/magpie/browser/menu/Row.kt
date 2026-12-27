package app.magpie.browser.menu

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.LocalUiTokens

val PANEL_PADDING = 4.dp
val ROW_HEIGHT = TARGET.dp
val ICON_SIZE = 20.dp

private val DIVIDER_INSET = 6.dp
private val DIVIDER_SIDE = DIVIDER_INSET - PANEL_PADDING

@Composable
fun Divider(modifier: Modifier = Modifier) {
    HorizontalDivider(
        modifier.padding(horizontal = DIVIDER_SIDE, vertical = 2.dp),
        color = LocalUiTokens.current.hairline,
    )
}

@Composable
fun Heading(text: String) {
    Text(
        text.uppercase(),
        modifier = Modifier.padding(start = 10.dp, end = 10.dp, top = 8.dp, bottom = 2.dp),
        fontSize = 11.5.sp,
        fontWeight = FontWeight.SemiBold,
        letterSpacing = 0.7.sp,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

@Composable
fun Line(
    leading: @Composable () -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    color: Color = MaterialTheme.colorScheme.onSurface,
    trailing: @Composable RowScope.() -> Unit = {},
) {
    Row(
        Modifier.fillMaxWidth().height(ROW_HEIGHT).clip(CONTROL_SHAPE).then(modifier).padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        leading()
        Text(
            label,
            color = color,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.bodyLarge,
            modifier = Modifier.weight(1f),
        )
        trailing()
    }
}

@Composable
fun Glyph(icon: ImageVector, tint: Color = MaterialTheme.colorScheme.onSurfaceVariant) {
    Icon(icon, contentDescription = null, tint = tint, modifier = Modifier.size(ICON_SIZE))
}

@Composable
fun Item(icon: ImageVector, label: String, onClick: (() -> Unit)?, trailing: @Composable RowScope.() -> Unit = {}) {
    val colors = MaterialTheme.colorScheme
    val enabled = onClick != null
    Line(
        leading = { Glyph(icon, if (enabled) colors.onSurfaceVariant else colors.outline) },
        label = label,
        modifier = Modifier.clickable(enabled = enabled, onClick = onClick ?: {}),
        color = if (enabled) colors.onSurface else colors.outline,
        trailing = trailing,
    )
}
