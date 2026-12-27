package app.magpie.browser.media

import org.mozilla.geckoview.MediaSession

private const val ACTION_PLAY = "app.magpie.browser.media.PLAY"
private const val ACTION_PAUSE = "app.magpie.browser.media.PAUSE"

data class Media(
    val controller: MediaSession,
    val playing: Boolean = false,
    val title: String = "",
    val artist: String = "",
) {
    fun command(action: String?) {
        when (action) {
            ACTION_PLAY -> controller.play()
            ACTION_PAUSE -> controller.pause()
        }
    }

    fun toggle() = if (playing) {
        Triple(android.R.drawable.ic_media_pause, "Pause", ACTION_PAUSE)
    } else {
        Triple(android.R.drawable.ic_media_play, "Play", ACTION_PLAY)
    }
}
