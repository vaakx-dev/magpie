package app.magpie.browser.history

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.magpie.browser.browser.Browser
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Confirmation
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.MenuPanel
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.SearchBox
import app.magpie.browser.theme.Section
import app.magpie.browser.theme.SiteEntry
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.Title

@Composable
private fun Remove(onClick: () -> Unit) {
    IconButton(onClick = onClick, modifier = Modifier.size(44.dp), shape = CONTROL_SHAPE) {
        Icon(Icons.Outlined.Close, "Remove from history", Modifier.size(17.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
fun HistorySheet(browser: Browser, onDismiss: () -> Unit) {
    val history = browser.history
    var query by rememberSaveable { mutableStateOf("") }
    val groups by remember { derivedStateOf { grouped(matching(history.visits, query), System.currentTimeMillis()) } }
    var clearing by remember { mutableStateOf(false) }
    val settings = browser.settings
    MenuPanel(settings.menuStyle, settings.menuSide, settings.addressBar, onDismiss) {
        Row(
            Modifier.fillMaxWidth().padding(end = 12.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Title("History")
            TextAction("Clear", onClick = { clearing = true }, enabled = history.visits.isNotEmpty())
        }
        if (history.visits.isEmpty()) Note("Pages you visit show up here. Private tabs are never saved.")
        else SearchBox(
            query,
            "Search history",
            { query = it },
            Modifier.padding(start = GUTTER, end = GUTTER, top = 4.dp, bottom = 4.dp),
            containerColor = MaterialTheme.colorScheme.surfaceVariant,
        )
        if (history.visits.isNotEmpty() && groups.isEmpty()) Note("No pages match “${query.trim()}”.")
        LazyColumn(Modifier.heightIn(max = 480.dp)) {
            groups.forEach { group ->
                item(key = group.day) { Section(group.day.label) }
                items(group.visits, key = { it.url }) { visit ->
                    SiteEntry(
                        visit.url,
                        visit.title,
                        onClick = {
                            browser.load(visit.url)
                            onDismiss()
                        },
                        trailing = { Remove { history.forget(visit.url) } },
                    )
                }
            }
        }
    }
    if (!clearing) return
    Confirmation(
        "Clear history?",
        "Deletes every page in your history. Open tabs, bookmarks and cookies are kept.",
        "Clear",
        onConfirm = {
            history.clear()
            clearing = false
        },
        onDismiss = { clearing = false },
    )
}
