package app.magpie.browser.browser

import android.content.Context
import android.graphics.Rect
import android.os.Build
import android.view.MotionEvent
import android.view.ViewConfiguration
import androidx.swiperefreshlayout.widget.SwipeRefreshLayout
import org.mozilla.geckoview.GeckoResult
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoView
import org.mozilla.geckoview.PanZoomController
import org.mozilla.geckoview.PanZoomController.InputResultDetail
import kotlin.math.abs

private const val REFRESH_TIMEOUT_MS = 1200L
private const val EDGE_DP = 24
private const val FORWARD_DP = 72
private const val EXCLUSION_DP = 200

private fun byPage(handled: Int): Boolean =
    handled == PanZoomController.INPUT_RESULT_HANDLED || handled == PanZoomController.INPUT_RESULT_UNHANDLED

internal fun allowsForward(handled: Int, scroll: Int, overscroll: Int): Boolean {
    val horizontal = PanZoomController.SCROLLABLE_FLAG_LEFT or PanZoomController.SCROLLABLE_FLAG_RIGHT
    return byPage(handled) && scroll and horizontal == 0 && overscroll and PanZoomController.OVERSCROLL_FLAG_HORIZONTAL != 0
}

internal class ForwardPull(private val startX: Float, private val startY: Float, private val slop: Float) {
    var allowed = false
    private var cancelled = false

    fun distance(x: Float, y: Float): Float {
        val travel = startX - x
        val drift = abs(startY - y)
        if (travel < -slop || drift > slop && drift * 2 > travel) cancelled = true
        return if (cancelled || !allowed) 0f else travel
    }
}

private fun InputResultDetail.atTop(): Boolean = scrollableDirections() and PanZoomController.SCROLLABLE_FLAG_TOP == 0

private fun InputResultDetail.scrollableVertically(): Boolean =
    scrollableDirections() and (PanZoomController.SCROLLABLE_FLAG_TOP or PanZoomController.SCROLLABLE_FLAG_BOTTOM) != 0

private fun InputResultDetail.overscrollsVertically(): Boolean =
    overscrollDirections() and PanZoomController.OVERSCROLL_FLAG_VERTICAL != 0

private fun InputResultDetail.pullsPastTop(): Boolean = byPage(handledResult()) && atTop() && overscrollsVertically()

class PageView(context: Context) : GeckoView(context) {
    var onScrollDelta: (Float) -> Unit = {}
    var onScrollEnd: () -> Unit = {}

    private val density = resources.displayMetrics.density
    private val slop = ViewConfiguration.get(context).scaledTouchSlop.toFloat()
    private var forward: ForwardPull? = null
    var forwardSession: GeckoSession? = null
        set(value) {
            if (field === value) return
            field = value
            forward = null
            updateEdge()
        }

    private var gesture: GeckoResult<InputResultDetail>? = null
    private var lastTouchY = Float.NaN
    private var trackingScroll = false
    private var canScrollVertically = true

    init {
        isNestedScrollingEnabled = true
        importantForAutofill = IMPORTANT_FOR_AUTOFILL_YES
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        updateEdge()
    }

    private fun updateEdge() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return
        val bottom = height * 3 / 4
        systemGestureExclusionRects = if (forwardSession == null) emptyList() else listOf(
            Rect(width - (EDGE_DP * density).toInt(), (bottom - EXCLUSION_DP * density).toInt().coerceAtLeast(0), width, bottom),
        )
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        val result = onTouchEventForDetailResult(event)
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                lastTouchY = event.rawY
                trackingScroll = true
                canScrollVertically = true
                forward = if (forwardSession != null && event.x >= width - EDGE_DP * density) ForwardPull(event.x, event.y, slop) else null
                hold(result)
            }
            MotionEvent.ACTION_POINTER_DOWN -> {
                trackingScroll = false
                forward = null
                keep()
            }
            MotionEvent.ACTION_MOVE -> {
                val across = forward?.distance(event.x, event.y) ?: 0f
                if (across > slop) parent?.requestDisallowInterceptTouchEvent(true)
                if (across <= slop && trackingScroll && event.pointerCount == 1 && canScrollVertically && !lastTouchY.isNaN()) {
                    val deltaY = lastTouchY - event.rawY
                    if (deltaY != 0f) onScrollDelta(deltaY)
                }
                lastTouchY = event.rawY
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                val distance = forward?.distance(event.x, event.y) ?: 0f
                forward = null
                gesture = null
                if (event.actionMasked == MotionEvent.ACTION_UP && distance >= FORWARD_DP * density) {
                    forwardSession?.takeIf { it === session }?.goForward()
                }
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
            forward?.allowed = allowsForward(detail.handledResult(), detail.scrollableDirections(), detail.overscrollDirections())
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
