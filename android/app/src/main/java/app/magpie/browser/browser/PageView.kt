package app.magpie.browser.browser

import android.content.Context
import android.view.MotionEvent
import androidx.swiperefreshlayout.widget.SwipeRefreshLayout
import org.mozilla.geckoview.GeckoResult
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoView
import org.mozilla.geckoview.PanZoomController
import org.mozilla.geckoview.PanZoomController.InputResultDetail

private const val REFRESH_TIMEOUT_MS = 1200L

private fun InputResultDetail.byPage(): Boolean =
    handledResult() == PanZoomController.INPUT_RESULT_HANDLED || handledResult() == PanZoomController.INPUT_RESULT_UNHANDLED

private fun InputResultDetail.atTop(): Boolean = scrollableDirections() and PanZoomController.SCROLLABLE_FLAG_TOP == 0

private fun InputResultDetail.scrollableVertically(): Boolean =
    scrollableDirections() and (PanZoomController.SCROLLABLE_FLAG_TOP or PanZoomController.SCROLLABLE_FLAG_BOTTOM) != 0

private fun InputResultDetail.overscrollsVertically(): Boolean =
    overscrollDirections() and PanZoomController.OVERSCROLL_FLAG_VERTICAL != 0

private fun InputResultDetail.pullsPastTop(): Boolean = byPage() && atTop() && overscrollsVertically()

class PageView(context: Context) : GeckoView(context) {
    var onScrollDelta: (Float) -> Unit = {}
    var onScrollEnd: () -> Unit = {}

    private var gesture: GeckoResult<InputResultDetail>? = null
    private var lastTouchY = Float.NaN
    private var trackingScroll = false
    private var canScrollVertically = true

    init {
        isNestedScrollingEnabled = true
        importantForAutofill = IMPORTANT_FOR_AUTOFILL_YES
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        val result = onTouchEventForDetailResult(event)
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                lastTouchY = event.rawY
                trackingScroll = true
                canScrollVertically = true
                hold(result)
            }
            MotionEvent.ACTION_POINTER_DOWN -> {
                trackingScroll = false
                keep()
            }
            MotionEvent.ACTION_MOVE -> {
                if (trackingScroll && event.pointerCount == 1 && canScrollVertically && !lastTouchY.isNaN()) {
                    val deltaY = lastTouchY - event.rawY
                    if (deltaY != 0f) onScrollDelta(deltaY)
                }
                lastTouchY = event.rawY
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                if (trackingScroll) onScrollEnd()
                trackingScroll = false
                lastTouchY = Float.NaN
            }
        }
        return session != null
    }

    private fun keep() {
        gesture = null
        parent?.requestDisallowInterceptTouchEvent(true)
    }

    private fun hold(result: GeckoResult<InputResultDetail>) {
        keep()
        gesture = result
        result.accept { detail ->
            if (gesture !== result || detail == null) return@accept
            canScrollVertically = detail.scrollableVertically()
            if (detail.pullsPastTop()) parent?.requestDisallowInterceptTouchEvent(false)
        }
    }
}

class PageLayout(context: Context, private var backdrop: Int) : SwipeRefreshLayout(context) {
    val page = PageView(context)
    private val clearRefresh = Runnable { isRefreshing = false }
    private var lastLoadId = -1
    private var lastToolbarMaxHeight = -1
    private var lastVerticalClipping = Int.MIN_VALUE

    init {
        addView(page)
    }

    private fun cover() = page.coverUntilFirstPaint(backdrop)

    fun paint(backdrop: Int, circle: Int, spinner: Int) {
        this.backdrop = backdrop
        if (page.session == null) cover()
        setProgressBackgroundColorSchemeColor(circle)
        setColorSchemeColors(spinner)
    }

    fun show(session: GeckoSession) {
        if (page.session == session) return
        page.releaseSession()
        cover()
        page.setSession(session)
    }

    fun hide() {
        removeCallbacks(clearRefresh)
        isRefreshing = false
        page.releaseSession()
        cover()
    }

    fun reloadOnPull(onReload: () -> Unit) = setOnRefreshListener {
        removeCallbacks(clearRefresh)
        postDelayed(clearRefresh, REFRESH_TIMEOUT_MS)
        onReload()
    }

    fun observeLoad(loadId: Int) {
        if (loadId == lastLoadId) return
        lastLoadId = loadId
        if (!isRefreshing) return
        removeCallbacks(clearRefresh)
        isRefreshing = false
    }

    fun applyToolbar(maxHeightPx: Int, clippingPx: Int) {
        if (maxHeightPx != lastToolbarMaxHeight) {
            lastToolbarMaxHeight = maxHeightPx
            lastVerticalClipping = Int.MIN_VALUE
            page.setDynamicToolbarMaxHeight(maxHeightPx)
        }
        if (clippingPx != lastVerticalClipping) {
            lastVerticalClipping = clippingPx
            page.setVerticalClipping(clippingPx)
        }
    }
}
