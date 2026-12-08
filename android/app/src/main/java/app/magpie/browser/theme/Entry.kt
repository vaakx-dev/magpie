package app.magpie.browser.theme

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.favicon.Favicon

private val ICON_SIZE = 20.dp
private val SITE_ICON_SIZE = 26.dp
private val TOGGLE_WIDTH = 36.dp
private val TOGGLE_HEIGHT = 20.dp
private val TOGGLE_INSET = 3.dp
private val TOGGLE_KNOB = 14.dp
private val TOGGLE_TRAVEL = TOGGLE_WIDTH - TOGGLE_KNOB - TOGGLE_INSET * 2

@Composable
fun Section(text: String, meta: String? = null) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(start = GUTTER, end = GUTTER, top = 14.dp, bottom = 6.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text.uppercase(),
            fontSize = 11.5.sp,
            fontWeight = FontWeight.SemiBold,
            letterSpacing = 0.7.sp,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        meta?.let {
            Text(
                it,
                fontSize = 11.sp,
                style = MaterialTheme.typography.labelSmall.copy(fontFeatureSettings = "tnum"),
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun Line(
    leading: @Composable (() -> Unit)?,
    label: String,
    onClick: (() -> Unit)?,
    detail: String?,
    enabled: Boolean,
    trailing: @Composable (() -> Unit)?,
) {
    val color = if (enabled) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.outline
    val interaction = if (onClick != null) Modifier.clickable(enabled = enabled, onClick = onClick) else Modifier
    Row(
        Modifier.fillMaxWidth().then(interaction).padding(horizontal = GUTTER, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        leading?.invoke()
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(label, color = color, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.bodyLarge)
            detail?.let {
                Text(
                    it,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        trailing?.invoke()
    }
}

@Composable
fun Entry(
    icon: ImageVector?,
    label: String,
    onClick: (() -> Unit)? = null,
    detail: String? = null,
    enabled: Boolean = true,
    trailing: @Composable (() -> Unit)? = null,
) {
    val color = if (enabled) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.outline
    val leading: @Composable (() -> Unit)? = icon?.let { { Icon(it, contentDescription = null, tint = color, modifier = Modifier.size(ICON_SIZE)) } }
    Line(leading, label, onClick, detail, enabled, trailing)
}

@Composable
fun SiteEntry(url: String, title: String, onClick: () -> Unit, trailing: @Composable (() -> Unit)? = null) {
    val address = bare(url)
    Line({ Favicon(url, SITE_ICON_SIZE) }, title.ifBlank { address }, onClick, detail = address, enabled = true, trailing = trailing)
}

@Composable
fun Toggle(checked: Boolean, onChange: (Boolean) -> Unit) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    val knobOffset by animateDpAsState(
        targetValue = if (checked) TOGGLE_TRAVEL else 0.dp,
        animationSpec = tween(TRANSITION_MS),
        label = "toggleOffset",
    )
    val trackColor by animateColorAsState(
        targetValue = if (checked) colors.onSurface else tokens.switchOff,
        animationSpec = tween(TRANSITION_MS),
        label = "toggleTrack",
    )
    val knobColor by animateColorAsState(
        targetValue = if (checked) tokens.onInk else Color.White,
        animationSpec = tween(TRANSITION_MS),
        label = "toggleKnob",
    )
    Box(
        Modifier.size(TOGGLE_WIDTH, TOGGLE_HEIGHT)
            .clip(CircleShape)
            .background(trackColor)
            .toggleable(value = checked, role = Role.Switch, onValueChange = onChange)
            .padding(TOGGLE_INSET),
    ) {
        Box(
            Modifier.offset(x = knobOffset)
                .size(TOGGLE_KNOB)
                .clip(CircleShape)
                .background(knobColor),
        )
    }
}

@Composable
fun ToggleEntry(icon: ImageVector?, label: String, checked: Boolean, onChange: (Boolean) -> Unit, detail: String? = null) {
    Entry(icon, label, onClick = { onChange(!checked) }, detail = detail) { Toggle(checked, onChange) }
}

@Composable
fun RadioEntry(label: String, selected: Boolean, onSelect: () -> Unit, detail: String? = null) {
    Entry(null, label, onClick = onSelect, detail = detail) {
        RadioButton(selected = selected, onClick = onSelect)
    }
}
