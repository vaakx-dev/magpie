package app.magpie.browser.find

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.KeyboardArrowDown
import androidx.compose.material.icons.outlined.KeyboardArrowUp
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Tab
import app.magpie.browser.theme.CARD_MARGIN
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.INNER_SHAPE
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoSession.FinderResult

private val CLEAR_BUTTON_SIZE = 44.dp

internal fun matchLabel(query: String, current: Int, total: Int): String? {
    if (query.isEmpty()) return null
    if (total == 0) return "No matches"
    return "$current/$total"
}

@Composable
private fun Action(icon: ImageVector, description: String, enabled: Boolean = true, onClick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    IconButton(onClick = onClick, enabled = enabled, shape = INNER_SHAPE) {
        Icon(icon, description, tint = if (enabled) colors.onSurface else colors.outline)
    }
}

@Composable
private fun ClearButton(onClick: () -> Unit) {
    IconButton(onClick = onClick, modifier = Modifier.size(CLEAR_BUTTON_SIZE), shape = INNER_SHAPE) {
        Icon(Icons.Outlined.Close, "Clear search", Modifier.size(18.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
fun FindBar(tab: Tab, initialQuery: String, onClose: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val finder = tab.session.finder
    val state = rememberTextFieldState(initialQuery)
    val focus = remember { FocusRequester() }
    var result by remember { mutableStateOf<FinderResult?>(null) }
    val query = state.text.toString()
    val total = result?.total ?: 0
    val hasMatches = total > 0
    val search = { term: String?, flags: Int -> finder.find(term, flags).accept { result = it } }
    LaunchedEffect(finder) {
        focus.requestFocus()
        snapshotFlow { state.text.toString() }.collect { term ->
            if (term.isEmpty()) {
                finder.clear()
                result = null
                return@collect
            }
            search(term, 0)
        }
    }
    DisposableEffect(finder) { onDispose { finder.clear() } }
    BackHandler(onBack = onClose)
    Surface(
        shape = CONTROL_SHAPE,
        color = colors.surface,
        contentColor = colors.onSurface,
        border = BorderStroke(HAIRLINE, colors.outlineVariant),
        shadowElevation = 3.dp,
        modifier = Modifier.fillMaxWidth().padding(horizontal = CARD_MARGIN, vertical = 8.dp).height(46.dp),
    ) {
        Row(Modifier.padding(start = 14.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            BasicTextField(
                state = state,
                lineLimits = TextFieldLineLimits.SingleLine,
                textStyle = MaterialTheme.typography.bodyLarge.copy(color = colors.onSurface),
                cursorBrush = SolidColor(colors.onSurface),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search, autoCorrectEnabled = false),
                onKeyboardAction = { if (hasMatches) search(null, 0) },
                decorator = { field ->
                    Box(contentAlignment = Alignment.CenterStart) {
                        if (query.isEmpty()) Text("Find in page", color = colors.onSurfaceVariant, style = MaterialTheme.typography.bodyLarge)
                        field()
                    }
                },
                modifier = Modifier.weight(1f).focusRequester(focus),
            )
            if (query.isNotEmpty()) ClearButton { state.clearText() }
            result?.let { current ->
                matchLabel(query, current.current, current.total)?.let { label ->
                    Text(
                        label,
                        color = if (current.total == 0) colors.outline else colors.onSurfaceVariant,
                        style = MaterialTheme.typography.bodySmall.copy(fontFeatureSettings = "tnum"),
                        maxLines = 1,
                        modifier = Modifier.padding(horizontal = 8.dp),
                    )
                }
            }
            Action(Icons.Outlined.KeyboardArrowUp, "Previous match", enabled = hasMatches) {
                search(null, GeckoSession.FINDER_FIND_BACKWARDS)
            }
            Action(Icons.Outlined.KeyboardArrowDown, "Next match", enabled = hasMatches) {
                search(null, 0)
            }
            Action(Icons.Outlined.Close, "Close find", onClick = onClose)
        }
    }
}
