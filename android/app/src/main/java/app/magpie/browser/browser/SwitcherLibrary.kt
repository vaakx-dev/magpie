package app.magpie.browser.browser

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.RemoveCircleOutline
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.favicon.Favicon
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.TextAction
import app.magpie.browser.theme.host

@Composable
private fun LibraryRow(title: String, url: String, detail: String? = null, remove: (() -> Unit)? = null, open: (() -> Unit)? = null) {
    val colors = MaterialTheme.colorScheme
    Row(Modifier.fillMaxWidth().heightIn(min = 64.dp).clip(CONTROL_SHAPE).background(colors.surface)
        .then(if (open == null) Modifier else Modifier.clickable(onClick = open)).padding(horizontal = 12.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Favicon(url, 40.dp)
        Column(Modifier.weight(1f)) {
            Text(title.ifBlank { host(url) }, maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 14.sp, lineHeight = 20.sp)
            Text(host(url), maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 12.sp, lineHeight = 16.sp, color = colors.onSurfaceVariant)
            if (detail != null) Text(detail, maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 12.sp)
        }
        if (remove != null) IconButton(onClick = remove) { Icon(Icons.Outlined.RemoveCircleOutline, "Remove from Play Later") }
    }
}

internal fun LazyGridScope.library(switcher: Switcher, hero: Hero) {
    val browser = switcher.browser
    val state = switcher.state
    val query = state.query.trim()
    when (state.mode) {
        Mode.Archive -> {
            val entries = browser.archive.items.asReversed().filter { matches(query, it.tab.title, it.tab.url) }
            if (entries.isEmpty()) item { Note(if (query.isEmpty()) "No archived tabs" else "No matching tabs") }
            items(entries) { entry ->
                LibraryRow(entry.tab.title, entry.tab.url) {
                    browser.restoreArchived(entry)
                    hero.hide()
                }
            }
        }
        Mode.Saved -> {
            val entries = browser.favorites.list.filter {
                (!state.later || it.later) && (matches(query, it.title, it.url) || it.folder.contains(query, true))
            }
            if (entries.isEmpty()) item { Note(if (query.isEmpty()) "No saved pages" else "No matching pages") }
            items(entries) { entry ->
                val remove = if (state.later) ({ browser.favorites.replace(entry, entry.copy(later = false)) }) else null
                LibraryRow(entry.title, entry.url, remove = remove) {
                    browser.open(switcher.space)?.load(entry.url)
                    hero.hide()
                }
            }
        }
        Mode.RecentlyClosed -> {
            fun restore(batch: ClosedBatch) {
                browser.reopen(batch)
                hero.hide()
            }
            val detail = state.detail
            if (detail != null) {
                items(detail.tabs) { LibraryRow(it.tab.title, it.tab.url) }
                item { TextAction("Restore ${detail.tabs.size} tabs", onClick = { restore(detail) }) }
                return
            }
            val entries = browser.closed.recent.mapNotNull { batch ->
                batch.tabs.firstOrNull { matches(query, it.tab.title, it.tab.url) }?.let { batch to it }
            }
            if (entries.isEmpty()) item { Note(if (query.isEmpty()) "No recently closed tabs" else "No matching tabs") }
            items(entries) { (batch, entry) ->
                val multi = batch.tabs.size > 1
                val source = switcher.spaces.firstOrNull { it.id == entry.space }?.name.orEmpty()
                val label = if (multi) "${batch.tabs.size} tabs · $source" else null
                LibraryRow(entry.tab.title, entry.tab.url, label) {
                    if (multi) state.detail = batch else restore(batch)
                }
            }
        }
        else -> Unit
    }
}
