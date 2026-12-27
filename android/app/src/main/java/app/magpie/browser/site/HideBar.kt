package app.magpie.browser.site

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Tab
import app.magpie.browser.theme.TextAction

@Composable
internal fun HideBar(tab: Tab, modifier: Modifier) {
    val count = tab.selections.size
    val label = when (count) {
        0 -> "Tap an item to hide it"
        1 -> "1 item hidden"
        else -> "$count items hidden"
    }
    Surface(modifier.fillMaxWidth()) {
        Row(Modifier.padding(horizontal = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(label, Modifier.weight(1f))
            if (count > 0) TextAction("Undo", tab::undoHidden)
            TextAction("Done", { tab.selectItems(false) })
        }
    }
}
