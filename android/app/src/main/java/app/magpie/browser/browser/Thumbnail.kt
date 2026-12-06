package app.magpie.browser.browser

import android.graphics.Bitmap
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.unit.IntSize
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext
import org.mozilla.geckoview.GeckoView
import kotlin.coroutines.resume

private const val THUMBNAIL_WIDTH_PX = 480

fun thumbnailSize(page: IntSize): IntSize? {
    if (page.width <= 0 || page.height <= 0) return null
    val height = (page.height.toLong() * THUMBNAIL_WIDTH_PX / page.width).toInt()
    return IntSize(THUMBNAIL_WIDTH_PX, height.coerceAtLeast(1))
}

private fun thumbnail(page: Bitmap): ImageBitmap? {
    val size = thumbnailSize(IntSize(page.width, page.height))
    val scaled = size?.let { Bitmap.createScaledBitmap(page, it.width, it.height, true) }
    if (scaled !== page) page.recycle()
    return scaled?.asImageBitmap()
}

suspend fun GeckoView.capturePixelsBitmap(): Bitmap? = suspendCancellableCoroutine { continuation ->
    capturePixels().accept(
        { page -> continuation.resume(page) { _, late, _ -> late?.recycle() } },
        { continuation.resume(null) },
    )
}

suspend fun snapshot(view: GeckoView): ImageBitmap? {
    val page = view.capturePixelsBitmap() ?: return null
    return withContext(Dispatchers.Default) { thumbnail(page) }
}
