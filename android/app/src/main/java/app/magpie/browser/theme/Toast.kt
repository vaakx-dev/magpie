package app.magpie.browser.theme

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.union
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupProperties
import kotlinx.coroutines.delay
import kotlin.time.Duration.Companion.milliseconds

private val LINGER = 2400.milliseconds
private val ACTION_LINGER = 4000.milliseconds
private val LIFT = 136.dp
private val ELEVATION = 6.dp

val LocalToast = staticCompositionLocalOf<Toast> { error("No toast host is provided") }

class Toast {
    class Message(
        val text: String,
        val actionLabel: String? = null,
        val onAction: (() -> Unit)? = null,
    )

    var message by mutableStateOf<Message?>(null)
        private set

    fun show(text: String, actionLabel: String? = null, onAction: (() -> Unit)? = null) {
        message = Message(text, actionLabel, onAction)
    }

    fun expire(shown: Message) {
        if (message == shown) message = null
    }
}

@Composable
fun ToastHost() {
    val toast = LocalToast.current
    val message = toast.message ?: return
    val colors = MaterialTheme.colorScheme
    val density = LocalDensity.current
    val liftPx = WindowInsets.ime.union(WindowInsets.navigationBars).getBottom(density) + with(density) { LIFT.roundToPx() }
    val actionable = message.actionLabel != null && message.onAction != null
    LaunchedEffect(message) {
        delay(if (actionable) ACTION_LINGER else LINGER)
        toast.expire(message)
    }
    Popup(alignment = Alignment.BottomCenter, offset = IntOffset(0, -liftPx), properties = PopupProperties(focusable = false)) {
        Row(
            Modifier.padding(horizontal = GUTTER)
                .shadow(ELEVATION, CONTROL_SHAPE)
                .clip(CONTROL_SHAPE)
                .background(colors.inverseSurface)
                .padding(start = 14.dp, end = if (actionable) 8.dp else 14.dp, top = 8.dp, bottom = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (!actionable) {
                Icon(Icons.Outlined.Check, contentDescription = null, tint = colors.inverseOnSurface, modifier = Modifier.size(16.dp))
            }
            Text(message.text, color = colors.inverseOnSurface, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyMedium)
            if (actionable) {
                Text(
                    message.actionLabel,
                    color = colors.inverseOnSurface,
                    fontWeight = FontWeight.SemiBold,
                    style = MaterialTheme.typography.bodyMedium,
                    modifier = Modifier
                        .clip(INNER_SHAPE)
                        .background(colors.inverseOnSurface.copy(alpha = 0.14f))
                        .clickable {
                            toast.expire(message)
                            message.onAction.invoke()
                        }
                        .padding(horizontal = 10.dp, vertical = 4.dp),
                )
            }
        }
    }
}
