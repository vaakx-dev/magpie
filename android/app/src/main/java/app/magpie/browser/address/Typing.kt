package app.magpie.browser.address

import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.widthIn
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
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.ContentPasteGo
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
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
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
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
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
import app.magpie.browser.space.ordinary
import app.magpie.browser.theme.CARD_SHAPE
import app.magpie.browser.theme.CONTROL_SHAPE
import app.magpie.browser.theme.GUTTER
import app.magpie.browser.theme.HAIRLINE
import app.magpie.browser.theme.LocalUiTokens
import app.magpie.browser.theme.TRANSITION_MS
import kotlinx.coroutines.delay

private val FIELD_HEIGHT = 48.dp
private val ROW_HEIGHT = 52.dp
private val FILL_BUTTON_SIZE = 48.dp
private const val COMPLETION_ALPHA = 0.55f
internal val QUICK_TOKENS = listOf(".", "/", "-", ".com")

private val SOURCE_ICONS = mapOf(
    Source.Find to Icons.Outlined.Search,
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
    copy(context, "Link", tab.url, if (tab.space.ordinary) Content.Plain else Content.Secret)
    onMessage("Link copied")
}

internal fun TextFieldState.insert(token: String?) {
    if (token.isNullOrBlank()) return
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
            Modifier.widthIn(max = 112.dp).height(FIELD_HEIGHT).clip(CONTROL_SHAPE)
                .clickable { expanded = true }.padding(horizontal = 8.dp, vertical = 14.dp),
            fontSize = 14.sp,
            lineHeight = 20.sp,
            overflow = TextOverflow.Ellipsis,
            color = MaterialTheme.colorScheme.primary,
            maxLines = 1,
        )
        DropdownMenu(expanded, onDismissRequest = { expanded = false }) {
            SearchEngine.entries.filter { it != SearchEngine.Custom || draft.search.customValid }.forEach { engine ->
                DropdownMenuItem(
                    text = { Text(engine.label) },
                    trailingIcon = { if (engine == draft.search.engine) Icon(Icons.Outlined.Check, null) },
                    onClick = { draft.choose(engine); expanded = false },
                )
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
    BoxWithConstraints(Modifier.fillMaxWidth().padding(horizontal = 12.dp)) {
        val separate = maxWidth < 336.dp
        Column(horizontalAlignment = Alignment.End) {
            if (separate && bottom) EnginePicker(draft)
            InputRow(draft, focus, completion, separate, onBack, onGo)
            if (separate && !bottom) EnginePicker(draft)
        }
    }
}

@Composable
private fun InputRow(
    draft: SearchDraft,
    focus: FocusRequester,
    completion: String?,
    separate: Boolean,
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
    Row(
        Modifier.fillMaxWidth()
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
            modifier = Modifier.weight(1f).padding(horizontal = 4.dp).focusRequester(focus).semantics {
                if (completion != null) customActions = listOf(CustomAccessibilityAction("Fill $completion") {
                    state.setTextAndPlaceCursorAtEnd(completion)
                    true
                })
            },
        )
        if (state.text.isNotEmpty()) Action(Icons.Outlined.Close, "Clear") { state.clearText() }
        if (!separate) EnginePicker(draft)
    }
}

@Composable
private fun QuickKey(label: String, modifier: Modifier, enabled: Boolean = true, onClick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Box(
        modifier.height(48.dp).clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, color = if (enabled) colors.onSurface else colors.outline, fontSize = 16.sp, fontWeight = FontWeight.Medium)
    }
}

@Composable
private fun QuickKeys(field: TextFieldState, canPaste: Boolean, onPaste: () -> Unit) {
    HorizontalDivider(thickness = HAIRLINE, color = LocalUiTokens.current.hairline)
    Row(Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.surface)) {
        QUICK_TOKENS.forEach { token -> QuickKey(token, Modifier.weight(1f)) { field.insert(token) } }
        QuickKey("Paste", Modifier.weight(1f), enabled = canPaste, onClick = onPaste)
    }
}

@Composable
private fun clipboardText(): String? {
    if (!LocalWindowInfo.current.isWindowFocused) return null
    val context = LocalContext.current
    val manager = context.getSystemService(ClipboardManager::class.java) ?: return null
    var text by remember(manager) { mutableStateOf<String?>(null) }
    DisposableEffect(manager) {
        val listener = ClipboardManager.OnPrimaryClipChangedListener { text = paste(context) }
        manager.addPrimaryClipChangedListener(listener)
        text = paste(context)
        onDispose { manager.removePrimaryClipChangedListener(listener) }
    }
    return text
}

@Composable
private fun Current(tab: Tab, onMessage: (String) -> Unit, onEdit: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val context = LocalContext.current
    Row(
        Modifier.padding(start = 12.dp, end = 12.dp, top = 10.dp)
            .fillMaxWidth()
            .clip(CARD_SHAPE)
            .background(colors.surface)
            .border(HAIRLINE, colors.outlineVariant, CARD_SHAPE)
            .clickable(onClick = onEdit)
            .padding(start = 12.dp, end = 4.dp, top = 10.dp, bottom = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Favicon(tab.url, 34.dp, tab.retention)
        Column(Modifier.weight(1f)) {
            Text(tab.label, maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 14.sp, fontWeight = FontWeight.Medium)
            Text(tab.url, maxLines = 1, overflow = TextOverflow.Ellipsis, fontSize = 12.5.sp, color = colors.onSurfaceVariant)
        }
        Row {
            Action(Icons.Outlined.Share, "Share") { share(context, tab) }
            Action(Icons.Outlined.ContentCopy, "Copy URL") { copyLink(context, tab, onMessage) }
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
        Modifier.fillMaxWidth().height(ROW_HEIGHT).clickable(onClick = onOpen).padding(start = 12.dp, end = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Icon(SOURCE_ICONS.getValue(suggestion.source), contentDescription = null, Modifier.size(20.dp), tint = colors.onSurfaceVariant)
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
        Modifier.padding(start = 12.dp, end = 12.dp, top = 10.dp)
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
    val heading = "Recent"
    if (query.isBlank() && matches.isNotEmpty() && !reverseHeader) item { Label(heading) }
    items(matches, key = { "${it.source}:${it.target}" }) { suggestion ->
        Line(suggestion, query, onOpen = { onOpen(suggestion) }, onFill = { onFill(suggestion.target) })
    }
    if (query.isBlank() && matches.isNotEmpty() && reverseHeader) item { Label(heading) }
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
    val privateMode = !browser.space.ordinary
    val state = if (privateMode) remember(browser.space.id) { TextFieldState() } else key(browser.space.id) { rememberTextFieldState() }
    val focus = remember { FocusRequester() }
    val page = browser.tab?.takeUnless { it.blank }
    val clipped = if (privateMode) null else clipboardText()
    val favorites = if (privateMode) emptyList() else browser.favorites.list
    val visits = if (privateMode) emptyList() else browser.history.visits
    val query = state.text.toString()
    val bottom = browser.settings.addressBar == Edge.Bottom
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
            if (query.isEmpty()) page?.let { tab -> item { Current(tab, onMessage = onMessage, onEdit = { state.setTextAndPlaceCursorAtEnd(tab.url) }) } }
            if (query.isBlank() && browser.settings.homeFavorites && favorites.any(Favorite::home)) item { Grid(browser.favorites, onOpen = { open(it.url) }, onOpenInNewTab = openInNewTab) }
            if (!bottom || query.isBlank()) {
                suggestionRows(matches, query, reverseHeader = bottom, onOpen = choose, onFill = state::setTextAndPlaceCursorAtEnd)
            }
        }
        if (bottom) {
            Omnibox(draft, focus, completion, bottom = true, onBack = onDismiss, onGo = { open(query) })
        }
        QuickKeys(
            field = state,
            canPaste = privateMode || clipped != null,
            onPaste = { state.insert(if (privateMode) paste(context) else clipped) },
        )
    }
}
