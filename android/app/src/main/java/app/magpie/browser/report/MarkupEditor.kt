package app.magpie.browser.report

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.Undo
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.Draw
import androidx.compose.material.icons.outlined.Rectangle
import androidx.compose.material.icons.outlined.Title
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Dialog
import app.magpie.browser.theme.Field
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.SolidButton
import app.magpie.browser.theme.TextAction

private sealed interface TextPrompt {
    data class Add(val point: Point) : TextPrompt

    data class Edit(val callout: Mark.Callout) : TextPrompt
}

private fun MarkupTool.icon(): ImageVector = when (this) {
    MarkupTool.Draw -> Icons.Outlined.Draw
    MarkupTool.Text -> Icons.Outlined.Title
    MarkupTool.Hide -> Icons.Outlined.Rectangle
}

@Composable
private fun ToolStrip(selected: MarkupTool, onSelect: (MarkupTool) -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(
        Modifier
            .clip(CONTROL_SHAPE)
            .background(colors.surfaceVariant)
            .border(HAIRLINE, colors.outlineVariant, CONTROL_SHAPE)
            .padding(3.dp),
        horizontalArrangement = Arrangement.spacedBy(3.dp),
    ) {
        MarkupTool.entries.forEach { tool ->
            val chosen = tool == selected
            Row(
                Modifier
                    .clip(INNER_SHAPE)
                    .background(if (chosen) colors.onSurface else Color.Transparent)
                    .clickable { onSelect(tool) }
                    .padding(horizontal = 12.dp, vertical = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val tint = if (chosen) colors.surface else colors.onSurfaceVariant
                Icon(tool.icon(), contentDescription = null, tint = tint, modifier = Modifier.size(16.dp))
                Text(
                    tool.label,
                    color = tint,
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = if (chosen) FontWeight.SemiBold else FontWeight.Medium,
                )
            }
        }
    }
}

@Composable
private fun SwatchRow(selectedArgb: Int, onSelect: (Int) -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
        INK_SWATCHES.forEach { swatch ->
            val selected = swatch.argb == selectedArgb
            val ringColor = if (selected) colors.onSurface else colors.outlineVariant
            Box(
                Modifier
                    .size(30.dp)
                    .clip(CircleShape)
                    .border(if (selected) 2.dp else HAIRLINE, ringColor, CircleShape)
                    .padding(3.dp)
                    .clip(CircleShape)
                    .background(Color(swatch.argb))
                    .semantics { contentDescription = "${swatch.label} ink" }
                    .clickable { onSelect(swatch.argb) },
            )
        }
    }
}

@Composable
private fun CalloutDialog(
    prompt: TextPrompt,
    onSave: (String) -> Unit,
    onDelete: (() -> Unit)?,
    onDismiss: () -> Unit,
) {
    val initial = when (prompt) {
        is TextPrompt.Add -> ""
        is TextPrompt.Edit -> prompt.callout.text
    }
    val state = rememberTextFieldState(initial)
    val save = {
        onSave(state.text.toString())
        onDismiss()
    }
    Dialog(
        title = if (prompt is TextPrompt.Add) "Add label" else "Edit label",
        onDismiss = onDismiss,
        confirm = { SolidButton("Done", onClick = save, enabled = state.text.isNotBlank()) },
        cancel = {
            if (onDelete != null) {
                TextAction("Delete", onClick = {
                    onDelete()
                    onDismiss()
                })
            } else {
                TextAction("Cancel", onClick = onDismiss)
            }
        },
    ) {
        Field(state, "Label text", onDone = save)
    }
}

@Composable
fun MarkupEditor(reporter: Reporter, onNext: () -> Unit, onClose: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    var prompt by remember { mutableStateOf<TextPrompt?>(null) }

    BackHandler(onBack = onClose)

    Column(Modifier.fillMaxSize().background(colors.background)) {
        Row(
            Modifier
                .fillMaxWidth()
                .background(colors.surface)
                .statusBarsPadding()
                .padding(horizontal = 8.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconAction(Icons.Outlined.Close, "Close", onClick = onClose, tint = colors.onSurface)
            Text(
                "Mark up",
                Modifier.padding(start = 4.dp),
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                color = colors.onSurface,
            )
            Spacer(Modifier.weight(1f))
            SolidButton("Next", onClick = onNext)
        }
        HorizontalDivider(thickness = HAIRLINE, color = colors.outlineVariant)

        Box(Modifier.weight(1f).fillMaxWidth().padding(16.dp), contentAlignment = Alignment.Center) {
            AnnotatedScreenshot(
                bitmap = reporter.screenshot,
                marks = reporter.marks,
                modifier = Modifier.fillMaxSize(),
                interactive = true,
                tool = reporter.tool,
                colorArgb = reporter.colorArgb,
                onAddMark = reporter::addMark,
                onRequestTextAt = { point -> prompt = TextPrompt.Add(point) },
                onTapCallout = { callout -> prompt = TextPrompt.Edit(callout) },
                onMoveCallout = reporter::moveCallout,
            )
        }

        HorizontalDivider(thickness = HAIRLINE, color = colors.outlineVariant)
        Column(
            Modifier
                .fillMaxWidth()
                .background(colors.surface)
                .navigationBarsPadding()
                .padding(horizontal = 16.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ToolStrip(selected = reporter.tool, onSelect = { reporter.tool = it })
                Row(verticalAlignment = Alignment.CenterVertically) {
                    IconAction(
                        Icons.AutoMirrored.Outlined.Undo,
                        "Undo",
                        onClick = reporter::undo,
                        tint = if (reporter.marks.isNotEmpty()) colors.onSurface else colors.outline,
                    )
                    IconAction(
                        Icons.Outlined.DeleteOutline,
                        "Clear",
                        onClick = reporter::clear,
                        tint = if (reporter.marks.isNotEmpty()) colors.onSurface else colors.outline,
                    )
                }
            }
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SwatchRow(selectedArgb = reporter.colorArgb, onSelect = { reporter.colorArgb = it })
                Text(
                    when (reporter.tool) {
                        MarkupTool.Draw -> "Drag to draw"
                        MarkupTool.Text -> "Tap to add · drag to move"
                        MarkupTool.Hide -> "Drag to hide"
                    },
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.onSurfaceVariant,
                )
            }
        }
    }

    prompt?.let { active ->
        CalloutDialog(
            prompt = active,
            onSave = { text ->
                when (active) {
                    is TextPrompt.Add -> reporter.addCallout(text, active.point.x, active.point.y, reporter.colorArgb)
                    is TextPrompt.Edit -> reporter.updateCallout(active.callout.id, text)
                }
            },
            onDelete = (active as? TextPrompt.Edit)?.let { edit -> { reporter.removeCallout(edit.callout.id) } },
            onDismiss = { prompt = null },
        )
    }
}
