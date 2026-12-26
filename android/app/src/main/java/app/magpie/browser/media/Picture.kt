package app.magpie.browser.media

import android.app.PendingIntent
import android.app.PictureInPictureParams
import android.app.RemoteAction
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import android.os.Build
import android.util.Rational
import app.magpie.browser.Magpie
import app.magpie.browser.browser.Tab

internal data class VideoRatio(val width: Int, val height: Int)

internal tailrec fun videoRatio(width: Long, height: Long): VideoRatio {
    if (width <= 0 || height <= 0) return VideoRatio(16, 9)
    val ratio = width.toDouble() / height
    if (ratio >= 2.39) return VideoRatio(239, 100)
    if (ratio <= 1 / 2.39) return VideoRatio(100, 239)
    if (maxOf(width, height) > Int.MAX_VALUE) return videoRatio(width / 2, height / 2)
    return VideoRatio(width.toInt(), height.toInt())
}

class PictureControl : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val tab = (context.applicationContext as Magpie).browser.tab ?: return
        if (!tab.fullScreen || tab.key != intent.getStringExtra("tab")) return
        tab.media?.command(intent.action)
    }
}

private fun Context.control(tab: Tab, media: Media): RemoteAction {
    val (icon, label, action) = media.toggle()
    val intent = Intent(this, PictureControl::class.java).setAction(action).putExtra("tab", tab.key)
    val command = PendingIntent.getBroadcast(this, tab.id.toInt(), intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    return RemoteAction(Icon.createWithResource(this, icon), label, label, command)
}

internal fun Context.pictureParams(tab: Tab?, autoEnter: Boolean): PictureInPictureParams {
    val ratio = tab?.video ?: videoRatio(0, 0)
    val action = tab?.media?.let { control(tab, it) }
    val builder = PictureInPictureParams.Builder()
        .setAspectRatio(Rational(ratio.width, ratio.height))
        .setActions(listOfNotNull(action))
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) builder.setAutoEnterEnabled(autoEnter)
    return builder.build()
}
