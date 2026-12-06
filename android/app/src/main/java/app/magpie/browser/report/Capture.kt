package app.magpie.browser.report

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
import android.os.Handler
import android.os.Looper
import android.view.PixelCopy
import android.view.View
import android.view.Window
import app.magpie.browser.browser.capturePixelsBitmap
import kotlinx.coroutines.suspendCancellableCoroutine
import org.mozilla.geckoview.GeckoView
import kotlin.coroutines.resume

enum class CaptureSource { Window, PageOnly }

fun shouldCompositePage(source: CaptureSource, hasPageView: Boolean, pageVisible: Boolean): Boolean =
    source == CaptureSource.Window && hasPageView && pageVisible

private suspend fun copyWindow(window: Window): Bitmap? {
    val width = window.decorView.width
    val height = window.decorView.height
    if (width <= 0 || height <= 0) return null
    val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
    return suspendCancellableCoroutine { continuation ->
        try {
            PixelCopy.request(
                window,
                bitmap,
                { result ->
                    if (result == PixelCopy.SUCCESS) {
                        continuation.resume(bitmap) { _, late, _ -> late.recycle() }
                    } else {
                        bitmap.recycle()
                        continuation.resume(null)
                    }
                },
                Handler(Looper.getMainLooper()),
            )
        } catch (_: IllegalArgumentException) {
            bitmap.recycle()
            continuation.resume(null)
        }
    }
}

private fun viewBoundsInWindow(view: View): Rect? {
    if (!view.isAttachedToWindow || !view.isShown || view.width <= 0 || view.height <= 0) return null
    val location = IntArray(2)
    view.getLocationInWindow(location)
    return Rect(location[0], location[1], location[0] + view.width, location[1] + view.height)
}

private fun compositePage(windowBitmap: Bitmap, pageBitmap: Bitmap, destination: Rect): Bitmap {
    Canvas(windowBitmap).drawBitmap(pageBitmap, null, destination, Paint(Paint.FILTER_BITMAP_FLAG))
    pageBitmap.recycle()
    return windowBitmap
}

private suspend fun captureWindow(window: Window, pageView: GeckoView?, pageVisible: Boolean): Bitmap? {
    val windowBitmap = copyWindow(window)
    if (!shouldCompositePage(CaptureSource.Window, pageView != null, pageVisible)) return windowBitmap
    val pageBounds = pageView?.let(::viewBoundsInWindow)
    val pageBitmap = if (pageView != null && (windowBitmap == null || pageBounds != null)) {
        pageView.capturePixelsBitmap()
    } else {
        null
    }
    return when {
        windowBitmap != null && pageBitmap != null && pageBounds != null ->
            compositePage(windowBitmap, pageBitmap, pageBounds)
        windowBitmap != null -> {
            pageBitmap?.recycle()
            windowBitmap
        }
        else -> pageBitmap
    }
}

suspend fun captureScreenshot(
    window: Window,
    pageView: GeckoView?,
    source: CaptureSource,
    pageVisible: Boolean = true,
): Bitmap? = when (source) {
    CaptureSource.Window -> captureWindow(window, pageView, pageVisible)
    CaptureSource.PageOnly -> pageView?.capturePixelsBitmap()
}
