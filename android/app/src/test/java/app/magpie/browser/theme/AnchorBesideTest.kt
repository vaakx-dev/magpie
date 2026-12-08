package app.magpie.browser.theme

import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MenuSide
import org.junit.Assert.assertEquals
import org.junit.Test

class AnchorBesideTest {
    @Test
    fun bottomToolbarSitsAtGapAboveAnchorEvenWhenVisibleFrameIsShorter() {
        val gap = 21
        val bounds = PopupBounds(gapPx = gap, topPx = 136 + gap, bottomPx = 2400 - 63 - gap, widthPx = 1080)
        val provider = AnchorBeside(MenuSide.Right, Edge.Bottom, bounds)
        val anchor = IntRect(left = 944, top = 2185, right = 1059, bottom = 2337)
        val visibleDisplayFrameSize = IntSize(width = 1080, height = 2201)
        val content = IntSize(width = 756, height = 1400)

        val offset = provider.calculatePosition(anchor, visibleDisplayFrameSize, LayoutDirection.Ltr, content)

        assertEquals(anchor.right - content.width, offset.x)
        assertEquals(anchor.top - gap - content.height, offset.y)
        assertEquals(anchor.top - gap - bounds.topPx, provider.roomPx)
    }

    @Test
    fun bottomToolbarClampsAboveKeyboardWhenImeCoversAnchor() {
        val gap = 21
        val bounds = PopupBounds(gapPx = gap, topPx = 136 + gap, bottomPx = 2400 - 900 - gap, widthPx = 1080)
        val provider = AnchorBeside(MenuSide.Left, Edge.Bottom, bounds)
        val anchor = IntRect(left = 21, top = 2185, right = 136, bottom = 2337)
        val content = IntSize(width = 756, height = 600)

        val offset = provider.calculatePosition(anchor, IntSize(1080, 1400), LayoutDirection.Ltr, content)

        assertEquals(anchor.left, offset.x)
        assertEquals(bounds.bottomPx - content.height, offset.y)
        assertEquals(bounds.bottomPx - bounds.topPx, provider.roomPx)
    }

    @Test
    fun topToolbarSitsAtGapBelowAnchorWithFullRemainingRoom() {
        val gap = 21
        val bounds = PopupBounds(gapPx = gap, topPx = 136 + gap, bottomPx = 2400 - 63 - gap, widthPx = 1080)
        val provider = AnchorBeside(MenuSide.Right, Edge.Top, bounds)
        val anchor = IntRect(left = 944, top = 136, right = 1059, bottom = 288)
        val visibleDisplayFrameSize = IntSize(width = 1080, height = 2201)
        val content = IntSize(width = 756, height = 1400)

        val offset = provider.calculatePosition(anchor, visibleDisplayFrameSize, LayoutDirection.Ltr, content)

        assertEquals(anchor.right - content.width, offset.x)
        assertEquals(anchor.bottom + gap, offset.y)
        assertEquals(bounds.bottomPx - (anchor.bottom + gap), provider.roomPx)
    }
}
