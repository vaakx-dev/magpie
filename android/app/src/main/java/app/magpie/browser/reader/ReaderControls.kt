package app.magpie.browser.reader

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ChromeReaderMode
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Tab
import app.magpie.browser.menu.Divider
import app.magpie.browser.menu.Item
import app.magpie.browser.settings.ReaderFont
import app.magpie.browser.settings.ReaderSize
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.LocalUiTokens
import app.magpie.browser.theme.Section
import app.magpie.browser.theme.Sheet
import app.magpie.browser.theme.Title
import app.magpie.browser.theme.selectedSurface

private val BAR_ELEVATION = 4.dp
private val CHIP_HEIGHT = 36.dp
private val SEGMENT_HEIGHT = 34.dp
private val ACTION_INSET = 10.dp

@Composable
private fun <T> SegmentRow(
    options: List<T>,
    selected: T,
    label: (T) -> String,
    onPick: (T) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = GUTTER, vertical = 4.dp)
            .clip(CONTROL_SHAPE)
            .background(colors.surfaceVariant)
            .border(HAIRLINE, tokens.hairline, CONTROL_SHAPE)
            .padding(2.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        options.forEach { option ->
            val active = option == selected
            Box(
                Modifier
                    .weight(1f)
                    .height(SEGMENT_HEIGHT)
                    .then(if (active) Modifier.shadow(1.dp, INNER_SHAPE) else Modifier)
                    .clip(INNER_SHAPE)
                    .background(if (active) colors.selectedSurface else Color.Transparent)
                    .clickable { onPick(option) },
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    label(option),
                    color = if (active) colors.onSurface else colors.onSurfaceVariant,
                    fontSize = 13.sp,
                    fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
                    maxLines = 1,
                )
            }
        }
    }
}

@Composable
fun ReaderBar(
    onStyle: () -> Unit,
    onExit: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val haptics = LocalHapticFeedback.current
    Row(
        modifier
            .shadow(BAR_ELEVATION, CONTROL_SHAPE)
            .clip(CONTROL_SHAPE)
            .background(colors.surface)
            .border(HAIRLINE, colors.outlineVariant, CONTROL_SHAPE)
            .padding(start = 12.dp, end = 4.dp, top = 4.dp, bottom = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Icon(
            Icons.AutoMirrored.Outlined.ChromeReaderMode,
            contentDescription = null,
            tint = colors.onSurface,
            modifier = Modifier.size(16.dp),
        )
        Text(
            "Reader",
            color = colors.onSurface,
            fontSize = 13.sp,
            fontWeight = FontWeight.SemiBold,
        )
        Box(
            Modifier
                .height(CHIP_HEIGHT)
                .clip(INNER_SHAPE)
                .background(colors.surfaceVariant)
                .clickable(onClickLabel = "Reader appearance", onClick = onStyle)
                .padding(horizontal = 12.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                "Aa",
                color = colors.onSurface,
                fontSize = 13.sp,
                fontWeight = FontWeight.SemiBold,
            )
        }
        Box(
            Modifier
                .size(CHIP_HEIGHT)
                .clip(INNER_SHAPE)
                .clickable(onClickLabel = "Exit Reader Mode") {
                    haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    onExit()
                },
            contentAlignment = Alignment.Center,
        ) {
            Icon(Icons.Outlined.Close, contentDescription = "Exit Reader Mode", tint = colors.onSurfaceVariant, modifier = Modifier.size(16.dp))
        }
    }
}

@Composable
fun ReaderSheet(browser: Browser, tab: Tab, onDismiss: () -> Unit) {
    val settings = browser.settings
    Sheet(onDismiss) {
        Title("Reader Mode")
        Section("Font")
        SegmentRow(ReaderFont.entries, settings.readerFont, ReaderFont::label) { settings.readerFont = it }
        Section("Text size")
        SegmentRow(ReaderSize.entries, settings.readerSize, ReaderSize::label) { settings.readerSize = it }
        Column(Modifier.padding(horizontal = ACTION_INSET, vertical = 6.dp)) {
            Divider()
            Item(Icons.Outlined.Close, "Exit Reader Mode", onClick = {
                tab.exitReader()
                onDismiss()
            })
        }
    }
}
