package app.magpie.browser.report

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.Sheet
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.Title
import app.magpie.browser.theme.TonalButton

@Composable
fun PromptSheet(onReport: () -> Unit, onDismiss: () -> Unit) {
    Sheet(onDismiss = onDismiss) {
        Title("Report a problem?")
        Text(
            "Mark up your screenshot and share what went wrong.",
            modifier = Modifier.padding(horizontal = GUTTER, vertical = 4.dp),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Spacer(Modifier.height(12.dp))
        Row(
            Modifier.fillMaxWidth().padding(horizontal = GUTTER),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            TonalButton("Not now", onClick = onDismiss, modifier = Modifier.weight(1f))
            SolidButton("Report problem", onClick = onReport, modifier = Modifier.weight(1f))
        }
        Note("You can turn off Shake to report in Settings.")
    }
}
