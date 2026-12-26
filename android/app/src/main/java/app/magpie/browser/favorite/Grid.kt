package app.magpie.browser.favorite

import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.favicon.Favicon
import app.magpie.browser.theme.CARD_SHAPE

private val ICON_SIZE = 48.dp
private val ROW_GAP = 4.dp

@Composable
private fun Tile(
    favorite: Favorite,
    favorites: Favorites,
    onOpen: (Favorite) -> Unit,
    onOpenInNewTab: (Favorite) -> Unit,
    modifier: Modifier,
) {
    val colors = MaterialTheme.colorScheme
    var menu by remember { mutableStateOf(false) }
    Box(modifier) {
        Column(
            Modifier.fillMaxWidth().clip(CARD_SHAPE).combinedClickable(onLongClick = { menu = true }) { onOpen(favorite) }.padding(vertical = 4.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Favicon(favorite.url, ICON_SIZE)
            Text(
                favorite.title,
                Modifier.fillMaxWidth(),
                fontSize = 11.5.sp,
                color = colors.onSurfaceVariant,
                textAlign = TextAlign.Center,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        FavoriteMenu(favorite, favorites, menu, onOpenInNewTab, onDismiss = { menu = false })
    }
}

@Composable
fun Grid(
    favorites: Favorites,
    onOpen: (Favorite) -> Unit,
    onOpenInNewTab: (Favorite) -> Unit,
    extraCount: Int = 0,
    extra: @Composable (Int) -> Unit = {},
) {
    BoxWithConstraints(
        Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 14.dp, bottom = 6.dp),
        contentAlignment = Alignment.TopCenter,
    ) {
        val home = favorites.list.filter(Favorite::home)
        val total = home.size + extraCount
        val count = columns(maxWidth, total)
        Column(Modifier.width(gridWidth(count)), verticalArrangement = Arrangement.spacedBy(ROW_GAP)) {
            for (start in 0 until total step count) {
                Row(horizontalArrangement = Arrangement.spacedBy(TILE_GAP)) {
                    for (index in start until minOf(start + count, total)) {
                        val favorite = home.getOrNull(index)
                        if (favorite == null) extra(index - home.size)
                        else Tile(favorite, favorites, onOpen, onOpenInNewTab, Modifier.width(TILE_WIDTH))
                    }
                }
            }
        }
    }
}
