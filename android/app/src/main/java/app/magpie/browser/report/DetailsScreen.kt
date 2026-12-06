package app.magpie.browser.report

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.magpie.browser.settings.Settings
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.LocalToast
import app.magpie.browser.theme.SolidButton
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DiagnosticChips(diagnostics: Diagnostics) {
    val colors = MaterialTheme.colorScheme
    FlowRow(
        Modifier.fillMaxWidth().padding(top = 10.dp),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        diagnostics.chips().forEach { label ->
            Box(
                Modifier
                    .clip(INNER_SHAPE)
                    .background(colors.surfaceVariant)
                    .border(HAIRLINE, colors.outlineVariant, INNER_SHAPE)
                    .padding(horizontal = 8.dp, vertical = 4.dp),
            ) {
                Text(label, style = MaterialTheme.typography.labelSmall, color = colors.onSurfaceVariant)
            }
        }
    }
}

@Composable
fun DetailsScreen(
    reporter: Reporter,
    settings: Settings,
    onBackToMarkup: () -> Unit,
    onDone: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val context = LocalContext.current
    val toast = LocalToast.current
    val scope = rememberCoroutineScope()
    val note = rememberTextFieldState()
    val diagnostics = remember(context) { collectDiagnostics(context) }
    var sharing by remember { mutableStateOf(false) }

    BackHandler(onBack = onBackToMarkup)

    Column(Modifier.fillMaxSize().background(colors.background).imePadding()) {
        Row(
            Modifier
                .fillMaxWidth()
                .background(colors.surface)
                .statusBarsPadding()
                .padding(horizontal = 8.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconAction(Icons.AutoMirrored.Outlined.ArrowBack, "Back to markup", onClick = onBackToMarkup, tint = colors.onSurface)
            Text(
                "Report problem",
                Modifier.padding(start = 4.dp),
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                color = colors.onSurface,
            )
        }
        HorizontalDivider(thickness = HAIRLINE, color = colors.outlineVariant)

        Column(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(vertical = 16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Column(Modifier.fillMaxWidth().padding(horizontal = GUTTER), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .height(200.dp)
                        .clip(CARD_SHAPE)
                        .background(colors.surface)
                        .border(HAIRLINE, colors.outlineVariant, CARD_SHAPE)
                        .clickable(onClick = onBackToMarkup)
                        .padding(8.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    AnnotatedScreenshot(
                        bitmap = reporter.screenshot,
                        marks = reporter.marks,
                        modifier = Modifier.fillMaxSize(),
                    )
                }
                Text(
                    "Tap screenshot to edit markup",
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.onSurfaceVariant,
                )
            }

            Field(
                state = note,
                label = "What went wrong?",
                lineLimits = TextFieldLineLimits.MultiLine(minHeightInLines = 3, maxHeightInLines = 6),
            )

            Column(
                Modifier
                    .fillMaxWidth()
                    .padding(horizontal = GUTTER)
                    .clip(CARD_SHAPE)
                    .background(colors.surface)
                    .border(HAIRLINE, colors.outlineVariant, CARD_SHAPE)
                    .clickable { settings.reportDiagnostics = !settings.reportDiagnostics }
                    .padding(horizontal = 16.dp, vertical = 12.dp),
            ) {
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f).padding(end = 12.dp)) {
                        Text("Include diagnostics", style = MaterialTheme.typography.bodyLarge, color = colors.onSurface)
                        Text(
                            "App version, Android version, device model, and screen size",
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.onSurfaceVariant,
                        )
                    }
                    Switch(
                        checked = settings.reportDiagnostics,
                        onCheckedChange = { settings.reportDiagnostics = it },
                        colors = SwitchDefaults.colors(
                            checkedThumbColor = colors.surface,
                            checkedTrackColor = colors.onSurface,
                            uncheckedThumbColor = colors.onSurfaceVariant,
                            uncheckedTrackColor = colors.surfaceVariant,
                            uncheckedBorderColor = colors.outlineVariant,
                        ),
                    )
                }
                if (settings.reportDiagnostics) {
                    DiagnosticChips(diagnostics)
                }
            }
        }

        HorizontalDivider(thickness = HAIRLINE, color = colors.outlineVariant)
        Box(
            Modifier
                .fillMaxWidth()
                .background(colors.surface)
                .navigationBarsPadding()
                .padding(horizontal = GUTTER, vertical = 12.dp),
        ) {
            SolidButton(
                label = if (sharing) "Preparing report…" else "Share report",
                enabled = !sharing,
                modifier = Modifier.fillMaxWidth(),
                onClick = {
                    sharing = true
                    val selectedDiagnostics = if (settings.reportDiagnostics) diagnostics else null
                    val noteText = note.text.toString()
                    scope.launch {
                        val zip = runCatching {
                            withContext(Dispatchers.IO) {
                                buildReportZip(context, reporter.screenshot, reporter.marks, noteText, selectedDiagnostics)
                            }
                        }.getOrNull()
                        sharing = false
                        if (zip == null) {
                            toast.show("Couldn't create report")
                            return@launch
                        }
                        shareReportZip(context, zip)
                        onDone()
                    }
                },
            )
        }
    }
}
