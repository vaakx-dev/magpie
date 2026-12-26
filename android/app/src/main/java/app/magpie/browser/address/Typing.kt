package app.magpie.browser.address

import android.content.Context
import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldDecorator
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.ContentPasteGo
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material.icons.outlined.FindInPage
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.outlined.Language
import androidx.compose.material.icons.outlined.NorthWest
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.Share
import androidx.compose.material.icons.outlined.StarBorder
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.magpie.browser.browser.Browser
import app.magpie.browser.browser.Tab
import app.magpie.browser.clipboard.Content
import app.magpie.browser.clipboard.copy
import app.magpie.browser.clipboard.paste
import app.magpie.browser.favicon.Favicon
import app.magpie.browser.favorite.Favorite
import app.magpie.browser.favorite.Grid
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.Search
import app.magpie.browser.settings.SearchEngine
import app.magpie.browser.space.Profile
import app.magpie.browser.theme.CARD_MARGIN
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.LocalUiTokens
import app.magpie.browser.theme.TRANSITION_MS
import app.magpie.browser.theme.bare
import app.magpie.browser.theme.selectedSurface
import kotlinx.coroutines.delay

private val FIELD_HEIGHT = 46.dp
private val ROW_HEIGHT = 52.dp
private val FILL_BUTTON_SIZE = 44.dp
private val QUICK_KEY_HEIGHT = 32.dp
private const val COMPLETION_ALPHA = 0.55f
private val QUICK_TOKENS = listOf(".com", "/", ".")

private val SOURCE_ICONS = mapOf(
    Source.Find to Icons.Outlined.FindInPage,
    Source.Site to Icons.Outlined.Language,
    Source.Search to Icons.Outlined.Search,
    Source.Bookmark to Icons.Outlined.StarBorder,
    Source.History to Icons.Outlined.History,
)

private fun share(context: Context, tab: Tab) {
    val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, tab.url).putExtra(Intent.EXTRA_SUBJECT, tab.title)
    context.startActivity(Intent.createChooser(send, null))
}

private fun copyLink(context: Context, tab: Tab, onMessage: (String) -> Unit) {
    copy(context, "Link", tab.url, Content.Plain)
    onMessage("Link copied")
}

private fun TextFieldState.insert(token: String) {
    edit {
        val start = selection.min
        replace(start, selection.max, token)
        selection = TextRange(start + token.length)
    }
}

private fun emphasised(label: String, query: String, strong: SpanStyle): AnnotatedString = buildAnnotatedString {
    val text = query.trim()
    val start = if (text.isEmpty()) -1 else label.indexOf(text, ignoreCase = true)
    if (start < 0) {
        withStyle(strong) { append(label) }
        return@buildAnnotatedString
    }
    val end = start + text.length
    withStyle(strong) { append(label.substring(0, start)) }
    append(label.substring(start, end))
    withStyle(strong) { append(label.substring(end)) }
}

private fun ghostCompletion(query: String, completion: String?, tint: Color): AnnotatedString? {
    if (completion == null || query.isEmpty()) return null
    if (!completion.startsWith(query, ignoreCase = true) || completion.length <= query.length) return null
    return buildAnnotatedString {
        withStyle(SpanStyle(color = Color.Transparent)) { append(query) }
        withStyle(SpanStyle(color = tint)) { append(completion.substring(query.length)) }
    }
}

@Composable
private fun Action(icon: ImageVector, description: String, onClick: () -> Unit) {
    IconButton(onClick = onClick, shape = CONTROL_SHAPE, modifier = Modifier.size(40.dp)) {
        Icon(icon, description, Modifier.size(19.dp), tint = MaterialTheme.colorScheme.onSurface)
    }
}

internal class SearchDraft(val field: TextFieldState, default: Search) {
    var search by mutableStateOf(default)
        private set

    fun choose(engine: SearchEngine) {
        search = search.copy(engine = engine)
    }

    fun address(input: String = field.text.toString()): String = resolve(input, search)
}

@Composable
private fun EnginePicker(draft: SearchDraft) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        Text(
            draft.search.engine.label,
            Modifier.clip(CONTROL_SHAPE).clickable { expanded = true }.padding(horizontal = 8.dp, vertical = 12.dp),
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.primary,
            maxLines = 1,
        )
        DropdownMenu(expanded, onDismissRequest = { expanded = false }) {
            SearchEngine.entries.filter { it != SearchEngine.Custom || draft.search.customValid }.forEach { engine ->
                DropdownMenuItem(text = { Text(engine.label) }, onClick = { draft.choose(engine); expanded = false })
            }
        }
    }
}

@Composable
private fun Omnibox(
    draft: SearchDraft,
    focus: FocusRequester,
    completion: String?,
    bottom: Boolean,
    onBack: () -> Unit,
    onGo: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    val state = draft.field
    var focused by remember { mutableStateOf(false) }
    val borderColor by animateColorAsState(
        targetValue = if (focused) tokens.indicator else colors.outlineVariant,
        animationSpec = tween(TRANSITION_MS),
        label = "omniboxBorder",
    )
    val textStyle = MaterialTheme.typography.bodyLarge.copy(color = colors.onSurface)
    val ghost = ghostCompletion(state.text.toString(), completion, colors.onSurfaceVariant.copy(alpha = COMPLETION_ALPHA))
    val padding = if (bottom) PaddingValues(start = CARD_MARGIN, end = CARD_MARGIN, top = 8.dp, bottom = 6.dp) else PaddingValues(start = CARD_MARGIN, end = CARD_MARGIN, top = 10.dp)
    Row(
        Modifier.padding(padding)
            .fillMaxWidth()
            .height(FIELD_HEIGHT)
            .onFocusChanged { focused = it.hasFocus }
            .clip(CONTROL_SHAPE)
            .background(colors.surface)
            .border(HAIRLINE, borderColor, CONTROL_SHAPE),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Action(Icons.AutoMirrored.Outlined.ArrowBack, "Back", onBack)
        BasicTextField(
            state = state,
            lineLimits = TextFieldLineLimits.SingleLine,
            textStyle = textStyle,
            cursorBrush = SolidColor(colors.onSurface),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Go, autoCorrectEnabled = false),
            onKeyboardAction = { onGo() },
            decorator = TextFieldDecorator { field ->
                Box(contentAlignment = Alignment.CenterStart) {
                    if (state.text.isEmpty()) Text(PLACEHOLDER, style = MaterialTheme.typography.bodyLarge, color = colors.onSurfaceVariant)
                    ghost?.let { Text(it, style = textStyle, maxLines = 1, softWrap = false) }
                    field()
                }
            },
            modifier = Modifier.weight(1f).padding(horizontal = 4.dp).focusRequester(focus),
        )
        if (state.text.isNotEmpty()) Action(Icons.Outlined.Close, "Clear") { state.clearText() }
        EnginePicker(draft)
    }
}

@Composable
private fun QuickKey(label: String, highlighted: Boolean = false, onClick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val tokens = LocalUiTokens.current
    val fill = if (highlighted) colors.selectedSurface else colors.surfaceVariant
    Box(
        Modifier.height(QUICK_KEY_HEIGHT)
            .clip(CONTROL_SHAPE)
            .background(fill)
            .border(HAIRLINE, tokens.hairline, CONTROL_SHAPE)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            label,
            color = colors.onSurface,
            fontSize = 13.sp,
            fontWeight = FontWeight.Medium,
            maxLines = 1,
        )
    }
}

@Composable
private fun QuickKeys(completion: String?, onToken: (String) -> Unit, onComplete: (String) -> Unit, onPaste: () -> Unit) {
    val tokens = LocalUiTokens.current
    Column(Modifier.fillMaxWidth().background(tokens.page)) {
        HorizontalDivider(thickness = HAIRLINE, color = tokens.hairline)
        Row(
            Modifier.fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = CARD_MARGIN, vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            completion?.let { domain -> QuickKey(domain, highlighted = true) { onComplete(domain) } }
            QUICK_TOKENS.forEach { token -> QuickKey(token) { onToken(token) } }
            QuickKey("Paste", onClick = onPaste)
        }
    }
}

@Composable
private fun Current(tab: Tab, onMessage: (String) -> Unit, onEdit: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val context = LocalContext.current
    Row(
        Modifier.padding(start = CARD_MARGIN, end = CARD_MARGIN, top = 10.dp)
            .fillMaxWidth()
            .clip(CARD_SHAPE)
            .background(colors.surface)
            .border(HAIRLINE, colors.outlineVariant, CARD_SHAPE)
            .padding(start = 12.dp, end = 4.dp, top = 10.dp, bottom = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Favicon(tab.url, 34.dp, tab.retention)
        Column(Modifier.weight(1f)) {
            Text(tab.label, maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 14.sp, fontWeight = FontWeight.Medium)
            Text(bare(tab.url), maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 12.5.sp, color = colors.onSurfaceVariant)
        }
        Row {
            Action(Icons.Outlined.Share, "Share") { share(context, tab) }
            Action(Icons.Outlined.ContentCopy, "Copy URL") { copyLink(context, tab, onMessage) }
            Action(Icons.Outlined.Edit, "Edit URL", onEdit)
        }
    }
}

@Composable
private fun Label(text: String) {
    Text(
        text.uppercase(),
        Modifier.padding(start = GUTTER, end = GUTTER, top = 14.dp, bottom = 6.dp),
        fontSize = 11.5.sp,
        fontWeight = FontWeight.SemiBold,
        letterSpacing = 0.8.sp,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

@Composable
private fun Line(suggestion: Suggestion, query: String, onOpen: () -> Unit, onFill: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Row(
        Modifier.fillMaxWidth().height(ROW_HEIGHT).clickable(onClick = onOpen).padding(start = GUTTER, end = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Icon(SOURCE_ICONS.getValue(suggestion.source), contentDescription = null, Modifier.size(19.dp), tint = colors.onSurfaceVariant)
        Column(Modifier.weight(1f)) {
            Text(
                emphasised(suggestion.label, query, SpanStyle(color = colors.onSurface, fontWeight = FontWeight.Medium)),
                fontSize = 14.sp,
                color = colors.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (suggestion.detail.isNotEmpty()) Text(suggestion.detail, fontSize = 12.sp, color = colors.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        if (suggestion.source != Source.Find) IconButton(onClick = onFill, shape = CONTROL_SHAPE, modifier = Modifier.size(FILL_BUTTON_SIZE)) {
            Icon(Icons.Outlined.NorthWest, "Edit", Modifier.size(18.dp), tint = colors.onSurfaceVariant)
        }
    }
}

@Composable
private fun PasteAndGo(text: String, onGo: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val label = if (looksLikeAddress(text)) "Paste and go" else "Paste and search"
    Row(
        Modifier.padding(start = CARD_MARGIN, end = CARD_MARGIN, top = 10.dp)
            .fillMaxWidth()
            .clip(CARD_SHAPE)
            .background(colors.surface)
            .border(HAIRLINE, colors.outlineVariant, CARD_SHAPE)
            .clickable(onClick = onGo)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Icon(Icons.Outlined.ContentPasteGo, contentDescription = null, Modifier.size(20.dp), tint = colors.onSurface)
        Column(Modifier.weight(1f)) {
            Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 14.sp, fontWeight = FontWeight.Medium)
            Text(text, maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 12.5.sp, color = colors.onSurfaceVariant)
        }
    }
}

private fun LazyListScope.suggestionRows(
    matches: List<Suggestion>,
    query: String,
    reverseHeader: Boolean,
    onOpen: (Suggestion) -> Unit,
    onFill: (String) -> Unit,
) {
    val heading = if (query.isBlank()) "Recent" else "Suggestions"
    if (matches.isNotEmpty() && !reverseHeader) item { Label(heading) }
    items(matches, key = { "${it.source}:${it.target}" }) { suggestion ->
        Line(suggestion, query, onOpen = { onOpen(suggestion) }, onFill = { onFill(suggestion.target) })
    }
    if (matches.isNotEmpty() && reverseHeader) item { Label(heading) }
}

@Composable
fun Typing(
    browser: Browser,
    onDismiss: () -> Unit,
    onFind: (String) -> Unit,
    searchSuggestionsEnabled: Boolean = browser.settings.searchSuggestions,
    onMessage: (String) -> Unit = { browser.toast.show(it) },
) {
    val context = LocalContext.current
    val state = rememberTextFieldState()
    val focus = remember { FocusRequester() }
    val page = browser.tab?.takeUnless { it.blank }
    val clipped = remember(context) { paste(context) }
    val favorites = browser.favorites.list
    val visits = browser.history.visits
    val query = state.text.toString()
    val bottom = browser.settings.addressBar == Edge.Bottom
    val privateMode = browser.space.profile == Profile.Private
    val draft = remember(state) { SearchDraft(state, browser.settings.search) }
    val engine = draft.search.engine
    var remote by remember(query, engine, privateMode, searchSuggestionsEnabled) { mutableStateOf<List<String>>(emptyList()) }
    LaunchedEffect(query, engine, privateMode, searchSuggestionsEnabled) {
        if (!shouldFetchAutocomplete(query, privateMode, searchSuggestionsEnabled, engine)) return@LaunchedEffect
        delay(AUTOCOMPLETE_DEBOUNCE_MS)
        remote = fetchAutocomplete(query, engine, privateMode, searchSuggestionsEnabled)
    }
    val matches = suggestions(query, favorites, visits, remote, page?.url, browser.settings.localFirst)
    val completion = domainCompletion(query, favorites, visits)
    val open = { target: String ->
        if (target.isNotBlank()) browser.navigate(draft.address(target))
        onDismiss()
    }
    val choose = { suggestion: Suggestion ->
        if (suggestion.source == Source.Find) onFind(suggestion.target) else open(suggestion.target)
    }
    val openInNewTab = { favorite: Favorite ->
        browser.openInNewTab(favorite.url)
        onDismiss()
    }
    val pasteIntoField = {
        paste(context)?.let { state.setTextAndPlaceCursorAtEnd(it) } ?: Unit
    }
    LaunchedEffect(Unit) { focus.requestFocus() }
    BackHandler(onBack = onDismiss)
    Column(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).systemBarsPadding().imePadding()) {
        if (!bottom) Omnibox(draft, focus, completion, bottom = false, onBack = onDismiss, onGo = { open(query) })
        LazyColumn(
            Modifier.weight(1f),
            reverseLayout = bottom,
            contentPadding = PaddingValues(top = if (bottom) 8.dp else 0.dp, bottom = 8.dp),
        ) {
            if (bottom && query.isNotBlank()) {
                suggestionRows(matches, query, reverseHeader = true, onOpen = choose, onFill = state::setTextAndPlaceCursorAtEnd)
            }
            if (query.isEmpty() && clipped != null && clipped != page?.url) {
                item { PasteAndGo(clipped, onGo = { open(clipped) }) }
            }
            page?.let { tab -> item { Current(tab, onMessage = onMessage, onEdit = { state.setTextAndPlaceCursorAtEnd(tab.url) }) } }
            if (query.isBlank() && favorites.isNotEmpty()) item { Grid(browser.favorites, onOpen = { open(it.url) }, onOpenInNewTab = openInNewTab) }
            if (!bottom || query.isBlank()) {
                suggestionRows(matches, query, reverseHeader = bottom, onOpen = choose, onFill = state::setTextAndPlaceCursorAtEnd)
            }
        }
        if (bottom) {
            HorizontalDivider(thickness = HAIRLINE, color = LocalUiTokens.current.hairline)
            Omnibox(draft, focus, completion, bottom = true, onBack = onDismiss, onGo = { open(query) })
        }
        QuickKeys(
            completion = completion,
            onToken = state::insert,
            onComplete = state::setTextAndPlaceCursorAtEnd,
            onPaste = pasteIntoField,
        )
    }
}
