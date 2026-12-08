package app.magpie.browser.download

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.SystemClock
import androidx.core.content.ContextCompat

private const val CHANNEL_ID = "magpie_downloads"
private const val CHANNEL_NAME = "Downloads"
private const val NOTIFICATION_BASE_ID = 4200
private const val UPDATE_INTERVAL_MS = 400L

internal class DownloadNotifications(private val context: Context) {
    private val manager = context.getSystemService(NotificationManager::class.java)
    private var channelReady = false
    private val lastUpdated = mutableMapOf<Int, Long>()

    private fun permitted(): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    private fun ensureChannel() {
        if (channelReady || manager == null) return
        val channel = NotificationChannel(CHANNEL_ID, CHANNEL_NAME, NotificationManager.IMPORTANCE_LOW).apply {
            setShowBadge(false)
        }
        manager.createNotificationChannel(channel)
        channelReady = true
    }

    fun update(download: Download, force: Boolean = false) {
        if (manager == null || !permitted()) return
        val id = NOTIFICATION_BASE_ID + download.notificationId
        if (download.progress == Progress.Cancelled) {
            cancel(download)
            return
        }
        val now = SystemClock.elapsedRealtime()
        val previous = lastUpdated[id] ?: 0L
        if (!force && download.progress == Progress.Running && now - previous < UPDATE_INTERVAL_MS) return
        lastUpdated[id] = now

        runCatching {
            ensureChannel()
            val builder = Notification.Builder(context, CHANNEL_ID)
                .setSmallIcon(android.R.drawable.stat_sys_download)
                .setContentTitle(download.name)
                .setContentText(download.detail(context))
                .setOnlyAlertOnce(true)

            when (download.progress) {
                Progress.Running -> {
                    val total = download.total?.takeIf { it > 0 }
                    if (total != null) {
                        val percent = ((download.received * 100L) / total).toInt().coerceIn(0, 100)
                        builder.setProgress(100, percent, false)
                    } else {
                        builder.setProgress(0, 0, true)
                    }
                    builder.setOngoing(true)
                }
                Progress.Paused -> {
                    builder.setSmallIcon(android.R.drawable.ic_media_pause)
                    builder.setOngoing(false)
                }
                Progress.Done -> {
                    builder.setSmallIcon(android.R.drawable.stat_sys_download_done)
                    builder.setAutoCancel(true)
                    builder.setOngoing(false)
                    openIntent(download)?.let(builder::setContentIntent)
                }
                Progress.Failed -> {
                    builder.setSmallIcon(android.R.drawable.stat_notify_error)
                    builder.setAutoCancel(true)
                    builder.setOngoing(false)
                }
                Progress.Cancelled -> return
            }
            manager.notify(id, builder.build())
        }
    }

    fun cancel(download: Download) {
        val id = NOTIFICATION_BASE_ID + download.notificationId
        lastUpdated.remove(id)
        runCatching { manager?.cancel(id) }
    }

    private fun openIntent(download: Download): PendingIntent? {
        val uri = download.uri ?: return null
        val view = Intent(Intent.ACTION_VIEW)
            .setDataAndType(uri, download.type)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        return PendingIntent.getActivity(
            context,
            download.notificationId,
            view,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
