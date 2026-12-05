package app.magpie.browser.password

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.INNER_SHAPE
import kotlinx.coroutines.delay
import kotlin.time.Duration.Companion.seconds

private const val PERIOD_SECS = 30f
private val TICK = 1.seconds

@Composable
fun liveCode(vault: Vault, secret: String): Code? {
    var code by remember(secret) { mutableStateOf<Code?>(null) }
    LaunchedEffect(secret) {
        while (true) {
            code = vault.totp(secret)
            delay(TICK)
        }
    }
    return code
}

@Composable
fun CountdownRing(code: Code) {
    CircularProgressIndicator(
        progress = { (code.remainingSecs / PERIOD_SECS).coerceAtMost(1f) },
        modifier = Modifier.size(12.dp),
        color = MaterialTheme.colorScheme.onSurface,
        trackColor = MaterialTheme.colorScheme.outlineVariant,
        strokeWidth = 2.dp,
        gapSize = 0.dp,
    )
}

@Composable
fun TotpPill(vault: Vault, login: Login, onCopy: () -> Unit) {
    val code = liveCode(vault, login.totp) ?: return
    val colors = MaterialTheme.colorScheme
    Row(
        Modifier.height(28.dp)
            .clip(INNER_SHAPE)
            .background(colors.surfaceVariant)
            .border(HAIRLINE, colors.outlineVariant, INNER_SHAPE)
            .clickable(onClickLabel = "Copy verification code", onClick = onCopy)
            .padding(horizontal = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        CountdownRing(code)
        Text(spaced(code.digits), fontFamily = FontFamily.Monospace, fontWeight = FontWeight.SemiBold, fontSize = 13.sp, letterSpacing = 0.5.sp)
    }
}
