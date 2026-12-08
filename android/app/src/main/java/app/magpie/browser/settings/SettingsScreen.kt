package app.magpie.browser.settings

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.KeyboardArrowRight
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.browser.Browser
import app.magpie.browser.theme.CARD_MARGIN
import app.magpie.browser.theme.INNER_SHAPE
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.SearchBox
import app.magpie.browser.theme.Section

private val CATEGORY_GROUPS = listOf(
    "Browser" to listOf(Category.General, Category.Appearance, Category.Search),
    "Privacy & data" to listOf(Category.Privacy, Category.Passwords),
    "More" to listOf(Category.Addons, Category.About),
)

private fun on(enabled: Boolean): String = if (enabled) "on" else "off"

private fun summary(category: Category, browser: Browser): String {
    val settings = browser.settings
    return when (category) {
        Category.General -> "${browser.spaces.saved.size} spaces · Swipe tabs ${on(settings.swipeTabs)}"
        Category.Appearance -> "${settings.theme.label} theme · ${settings.menuStyle.label} menu · ${settings.menuSide.placement}"
        Category.Search -> settings.search.engine.label
        Category.Privacy -> "Magpie Shield ${on(settings.privacy.adBlock)} · Tracking protection ${on(settings.privacy.trackingProtection)}"
        Category.Passwords -> settings.passwordService.label
        Category.Addons -> "SponsorBlock ${on(settings.sponsorBlock.view?.enabled == true)} · Background play ${on(settings.backgroundPlay)}"
        Category.About -> "Version ${browser.updates.version} · ${settings.updateChannel.label} updates"
    }
}

@Composable
private fun CategoryRow(icon: ImageVector, title: String, detail: String, onOpen: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(
        Modifier.fillMaxWidth().clickable(onClick = onOpen)
            .padding(start = 14.dp, end = 12.dp, top = 10.dp, bottom = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(
            Modifier.size(32.dp)
                .clip(INNER_SHAPE)
                .background(colors.surfaceVariant),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, contentDescription = null, Modifier.size(18.dp), tint = colors.onSurface)
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(title, fontSize = 14.sp, fontWeight = FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(detail, fontSize = 12.sp, color = colors.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        Icon(Icons.AutoMirrored.Outlined.KeyboardArrowRight, contentDescription = null, tint = colors.onSurfaceVariant)
    }
}

private const val SLIDE_MS = 220
private const val FADE_MS = 160

@Composable
private fun Index(
    browser: Browser,
    scroll: ScrollState,
    query: String,
    onQueryChange: (String) -> Unit,
    onOpen: (Category) -> Unit,
) {
    SearchBox(query, "Search settings", onQueryChange, Modifier.padding(start = CARD_MARGIN, end = CARD_MARGIN, top = 10.dp, bottom = 4.dp))
    Column(Modifier.verticalScroll(scroll).padding(bottom = 24.dp)) {
        val typed = query.trim()
        if (typed.isEmpty()) {
            CATEGORY_GROUPS.forEach { (heading, categories) ->
                Section(heading)
                Card(
                    categories.map { category ->
                        { CategoryRow(category.icon, category.label, summary(category, browser)) { onOpen(category) } }
                    },
                )
            }
            return@Column
        }
        val matches = search(typed)
        if (matches.isEmpty()) {
            Note("No settings match “$typed”")
            return@Column
        }
        Card(
            matches.map { match ->
                { CategoryRow(match.category.icon, match.term, match.category.label) { onOpen(match.category) } }
            },
        )
    }
}

@Composable
fun SettingsScreen(browser: Browser, onBack: () -> Unit, onPasswords: () -> Unit) {
    var category by rememberSaveable { mutableStateOf<Category?>(null) }
    var query by rememberSaveable { mutableStateOf("") }
    val indexScroll = rememberScrollState()
    val close = { category = null }
    BackHandler { category?.let { close() } ?: onBack() }
    Surface(color = MaterialTheme.colorScheme.background, contentColor = MaterialTheme.colorScheme.onSurface) {
        AnimatedContent(
            targetState = category,
            modifier = Modifier.fillMaxSize().systemBarsPadding().imePadding(),
            transitionSpec = {
                val forward = initialState == null && targetState != null
                val direction = if (forward) 1 else -1
                (slideInHorizontally(tween(SLIDE_MS)) { it / 4 * direction } + fadeIn(tween(FADE_MS)))
                    .togetherWith(slideOutHorizontally(tween(SLIDE_MS)) { -it / 4 * direction } + fadeOut(tween(FADE_MS)))
            },
            label = "settingsPage",
        ) { open ->
            Column(Modifier.fillMaxSize()) {
                if (open == null) {
                    Bar("Settings", onBack)
                    Index(browser, indexScroll, query, onQueryChange = { query = it }) { category = it }
                } else {
                    Bar(open.label, close)
                    Column(Modifier.verticalScroll(rememberScrollState()).padding(bottom = 24.dp)) {
                        Page(open, browser, onPasswords, onBack)
                    }
                }
            }
        }
    }
}
