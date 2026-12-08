package app.magpie.browser.download

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.Delete
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.MoreVert
import androidx.compose.material.icons.outlined.Pause
import androidx.compose.material.icons.outlined.PlayArrow
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material.icons.outlined.Share
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.settings.MenuStyle
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Confirmation
import app.magpie.browser.theme.Entry
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.MenuPanel
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.Title

@Composable
private fun EmptyDownloads() {
    val colors = MaterialTheme.colorScheme
    Column(
        Modifier.fillMaxWidth().padding(horizontal = GUTTER, vertical = 28.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(
            Modifier.size(44.dp).clip(CONTROL_SHAPE).background(colors.surfaceVariant),
            contentAlignment = Alignment.Center,
        ) {
            Icon(Icons.Outlined.Download, contentDescription = null, modifier = Modifier.size(22.dp), tint = colors.onSurfaceVariant)
        }
        Text("No downloads yet", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = colors.onSurface)
        Text("Files you download appear here.", style = MaterialTheme.typography.bodySmall, color = colors.onSurfaceVariant)
    }
}

@Composable
private fun DownloadProgressBar(download: Download) {
    val colors = MaterialTheme.colorScheme
    val modifier = Modifier.fillMaxWidth().padding(horizontal = GUTTER).height(2.dp)
    when (val fraction = download.fraction) {
        null -> if (download.progress == Progress.Running) {
            LinearProgressIndicator(modifier, color = colors.onSurface, trackColor = colors.surfaceVariant, gapSize = 0.dp)
        }
        else -> LinearProgressIndicator(
            progress = { fraction },
            modifier = modifier,
            color = colors.onSurface,
            trackColor = colors.surfaceVariant,
            drawStopIndicator = {},
            gapSize = 0.dp,
        )
    }
}

@Composable
private fun DownloadOverflow(
    download: Download,
    onShare: () -> Unit,
    onRemove: () -> Unit,
    onDelete: () -> Unit,
) {
    var menu by remember { mutableStateOf(false) }
    Box {
        IconAction(Icons.Outlined.MoreVert, "Download options", onClick = { menu = true })
        DropdownMenu(
            expanded = menu,
            onDismissRequest = { menu = false },
            shape = CARD_SHAPE,
            containerColor = MaterialTheme.colorScheme.surface,
            tonalElevation = 0.dp,
        ) {
            if (download.progress == Progress.Done && download.uri != null) {
                DropdownMenuItem(
                    text = { Text("Share") },
                    leadingIcon = { Icon(Icons.Outlined.Share, contentDescription = null) },
                    onClick = {
                        menu = false
                        onShare()
                    },
                )
            }
            DropdownMenuItem(
                text = { Text("Remove from list") },
                leadingIcon = { Icon(Icons.Outlined.Close, contentDescription = null) },
                onClick = {
                    menu = false
                    onRemove()
                },
            )
            if (download.uri != null) {
                DropdownMenuItem(
                    text = { Text("Delete file") },
                    leadingIcon = { Icon(Icons.Outlined.Delete, contentDescription = null) },
                    onClick = {
                        menu = false
                        onDelete()
                    },
                )
            }
        }
    }
}

@Composable
private fun DownloadActions(
    download: Download,
    downloads: Downloads,
    onShare: () -> Unit,
    onDelete: () -> Unit,
) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        when (download.progress) {
            Progress.Running -> {
                if (download.canPause) IconAction(Icons.Outlined.Pause, "Pause", onClick = { downloads.pause(download) })
                IconAction(Icons.Outlined.Close, "Cancel", onClick = { downloads.cancel(download) })
            }
            Progress.Paused -> {
                if (download.canResume) IconAction(Icons.Outlined.PlayArrow, "Resume", onClick = { downloads.resume(download) })
                IconAction(Icons.Outlined.Close, "Cancel", onClick = { downloads.cancel(download) })
            }
            Progress.Failed, Progress.Cancelled -> {
                if (download.canRetry) IconAction(Icons.Outlined.Refresh, "Retry", onClick = { downloads.retry(download) })
                DownloadOverflow(download, onShare, onRemove = { downloads.remove(download) }, onDelete = onDelete)
            }
            Progress.Done -> {
                DownloadOverflow(download, onShare, onRemove = { downloads.remove(download) }, onDelete = onDelete)
            }
        }
    }
}

@Composable
fun DownloadsSheet(
    downloads: Downloads,
    onDismiss: () -> Unit,
    style: MenuStyle = MenuStyle.Sheet,
    side: MenuSide = MenuSide.Right,
    edge: Edge = Edge.Bottom,
) {
    val context = LocalContext.current
    var deleting by remember { mutableStateOf<Download?>(null) }
    val hasCompleted = downloads.list.any { it.progress == Progress.Done }
    MenuPanel(style, side, edge, onDismiss) {
        Row(
            Modifier.fillMaxWidth().padding(end = 12.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Title("Downloads")
            if (hasCompleted) TextAction("Clear completed", onClick = downloads::clearCompleted)
        }
        if (downloads.list.isEmpty()) EmptyDownloads()
        LazyColumn(Modifier.heightIn(max = 480.dp)) {
            items(downloads.list, key = Download::notificationId) { download ->
                Column {
                    Entry(
                        Icons.Outlined.Download,
                        download.name,
                        detail = download.detail(context),
                        enabled = download.progress == Progress.Done,
                        onClick = { download.open(context) },
                        trailing = {
                            DownloadActions(
                                download,
                                downloads,
                                onShare = { download.share(context) },
                                onDelete = { deleting = download },
                            )
                        },
                    )
                    if (download.progress == Progress.Running || download.progress == Progress.Paused) {
                        DownloadProgressBar(download)
                    }
                }
            }
        }
    }
    deleting?.let { target ->
        Confirmation(
            "Delete ${target.name}?",
            "Deletes the downloaded file from your device.",
            "Delete",
            onConfirm = {
                downloads.delete(target)
                deleting = null
            },
            onDismiss = { deleting = null },
        )
    }
}
