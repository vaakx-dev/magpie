package app.magpie.browser.report

import android.graphics.Bitmap
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

enum class ReportStep { Prompt, Markup, Details }

class Reporter {
    var step by mutableStateOf<ReportStep?>(null)
        private set

    var screenshot by mutableStateOf<Bitmap?>(null)
        private set

    var marks by mutableStateOf<List<Mark>>(emptyList())
        private set

    var tool by mutableStateOf(MarkupTool.Draw)

    var colorArgb by mutableStateOf(DEFAULT_INK)

    private var nextCalloutId = 1L

    val active: Boolean get() = step != null

    fun trigger(bitmap: Bitmap?) {
        recycleScreenshot()
        screenshot = bitmap
        marks = emptyList()
        tool = MarkupTool.Draw
        colorArgb = DEFAULT_INK
        step = ReportStep.Prompt
    }

    fun openMarkup() {
        step = ReportStep.Markup
    }

    fun openDetails() {
        step = ReportStep.Details
    }

    fun addMark(mark: Mark) {
        marks = marks + mark
    }

    fun addCallout(text: String, x: Float, y: Float, colorArgb: Int) {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return
        marks = marks + Mark.Callout(nextCalloutId++, trimmed, x.coerceIn(0f, 1f), y.coerceIn(0f, 1f), colorArgb)
    }

    fun moveCallout(id: Long, x: Float, y: Float) {
        marks = marks.map { mark ->
            if (mark is Mark.Callout && mark.id == id) mark.copy(x = x.coerceIn(0f, 1f), y = y.coerceIn(0f, 1f)) else mark
        }
    }

    fun updateCallout(id: Long, text: String) {
        val trimmed = text.trim()
        marks = if (trimmed.isEmpty()) {
            marks.filterNot { it is Mark.Callout && it.id == id }
        } else {
            marks.map { mark ->
                if (mark is Mark.Callout && mark.id == id) mark.copy(text = trimmed) else mark
            }
        }
    }

    fun removeCallout(id: Long) {
        marks = marks.filterNot { it is Mark.Callout && it.id == id }
    }

    fun undo() {
        if (marks.isNotEmpty()) marks = marks.dropLast(1)
    }

    fun clear() {
        marks = emptyList()
    }

    fun dismiss() {
        recycleScreenshot()
        marks = emptyList()
        step = null
    }

    private fun recycleScreenshot() {
        screenshot?.recycle()
        screenshot = null
    }
}
