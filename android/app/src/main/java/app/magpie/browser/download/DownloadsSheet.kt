package app.magpie.browser.download

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.Pause
import androidx.compose.material.icons.outlined.PlayArrow
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import app.magpie.browser.theme.Entry
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.IconAction
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.Sheet
import app.magpie.browser.theme.Title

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
private fun DownloadActions(download: Download, downloads: Downloads) {
    Row {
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
            }
            Progress.Done -> Unit
        }
    }
}

@Composable
fun DownloadsSheet(downloads: Downloads, onDismiss: () -> Unit) {
    val context = LocalContext.current
    Sheet(onDismiss) {
        Title("Downloads")
        if (downloads.list.isEmpty()) Note("Files you download show up here.")
        LazyColumn(Modifier.heightIn(max = 480.dp)) {
            items(downloads.list, key = Download::notificationId) { download ->
                Column {
                    Entry(
                        Icons.Outlined.Download,
                        download.name,
                        detail = download.detail(context),
                        enabled = download.progress == Progress.Done,
                        onClick = { download.open(context) },
                        trailing = { DownloadActions(download, downloads) },
                    )
                    if (download.progress == Progress.Running || download.progress == Progress.Paused) {
                        DownloadProgressBar(download)
                    }
                }
            }
        }
    }
}
