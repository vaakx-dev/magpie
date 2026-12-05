package app.magpie.browser.browser

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import app.magpie.browser.address.resolve
import app.magpie.browser.backup.Backup
import app.magpie.browser.download.Downloads
import app.magpie.browser.external.Apps
import app.magpie.browser.favicon.Favicons
import app.magpie.browser.favorite.Favorites
import app.magpie.browser.history.History
import app.magpie.browser.media.Playback
import app.magpie.browser.password.Autofill
import app.magpie.browser.password.Vault
import app.magpie.browser.permission.Permissions
import app.magpie.browser.privacy.Filter
import app.magpie.browser.prompt.Uploads
import app.magpie.browser.settings.Settings
import app.magpie.browser.site.Site
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import app.magpie.browser.space.Spaces
import app.magpie.browser.storage.JsonFile
import app.magpie.browser.storage.Retention
import app.magpie.browser.theme.Toast
import app.magpie.browser.update.Updates
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import org.mozilla.geckoview.GeckoResult
import org.mozilla.geckoview.WebExtension

private const val PREFERENCES = "magpie"
private const val TABS_FILE = "tabs.json"
private const val ZOOMS_FILE = "text-zoom.json"
private const val PAGE_ZOOMS_FILE = "zoom.json"
private const val HISTORY_FILE = "history.json"

private val Tab.saveable: Boolean get() = space.profile is Profile.Named && !blank

class Browser(private val context: Context) {
    val scope = MainScope()
    private val preferences = context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
    val settings = Settings(preferences)
    val spaces = Spaces(preferences)
    val favorites = Favorites(preferences)
    val history = History(JsonFile(context, HISTORY_FILE, scope), preferences)
    val downloads = Downloads(context, scope)
    val favicons = Favicons(context, scope)
    val uploads = Uploads(context, scope)
    val vault = Vault(context)
    val toast = Toast()
    val autofill = Autofill(context, vault, settings, toast, scope)
    val zooms = Zooms(JsonFile(context, ZOOMS_FILE, scope)).also { context.deleteFile(PAGE_ZOOMS_FILE) }
    var privateZooms = zooms.inMemory()
        private set
    val permissions = Permissions(preferences)
    val apps = Apps(context)
    val engine = Engine(context, settings, scope)
    val updates = Updates(context, scope, settings, beforeInstall = ::flush)

    val tabs = mutableStateListOf<Tab>()
    var space by mutableStateOf(spaces.saved.first())
        private set
    var linked by mutableStateOf<Long?>(null)
        private set
    private val selected = mutableStateMapOf<String, Tab>()
    val closed = ClosedTabs()
    private val tabStore = TabStore(JsonFile(context, TABS_FILE, scope))
    private var extension: WebExtension? = null
    var foreground = false
        private set
    private var nextTabId = 0L

    val tab: Tab? get() = selected[space.id]

    val spaceTabs: List<Tab> get() = tabs.filter { it.space == space }

    val playing: Tab? get() = tabs.find { it.media?.playing == true } ?: tabs.find { it.media != null }

    init {
        scope.launch { history.load() }
        engine.install(::connect)
        if (settings.privacy.clearOnExit) clearBrowsingData()
        restoreTabs()
        followTabs()
        followSettings()
        updates.checkIfDue()
    }

    fun load(input: String) {
        if (input.isBlank()) return
        (tab ?: open()).load(address(input))
    }

    fun openInNewTab(input: String) = open().load(address(input))

    fun open(space: Space = this.space): Tab = adopt(space).also { it.session.open(engine.runtime) }

    fun openPrivate(): Tab = open(Space.PRIVATE)

    fun adopt(space: Space): Tab = place(create(space))

    fun openLink(address: String) {
        val target = space.takeIf { it.profile is Profile.Named } ?: spaces.saved.first()
        val tab = create(target).also { it.restore(SavedTab(clean(address), "")) }
        linked = place(tab).id
    }

    fun select(tab: Tab) {
        this.tab?.takeIf { it != tab }?.session?.exitFullScreen()
        selected[tab.space.id] = tab
        switch(tab.space)
    }

    fun close(tab: Tab) = close(listOf(tab))

    fun close(closing: List<Tab>) {
        val before = tabs.toList()
        closing.forEach { tab ->
            keepForUndo(tab)
            tabs -= tab
        }
        settle(closing, before)
    }

    fun undo() {
        val last = closed.pop() ?: return
        val space = spaces.saved.find { it.id == last.space } ?: return
        select(restore(space, last.tab, last.index.coerceAtMost(tabs.size)))
    }

    fun neighbour(step: Int): Tab? {
        val siblings = spaceTabs
        return siblings.getOrNull(siblings.indexOf(tab) + step)
    }

    fun exit() {
        if (!settings.privacy.clearOnExit) return
        discard(tabs.toList())
        clearBrowsingData()
    }

    fun clearBrowsingData() {
        history.clear()
        favicons.clear()
        downloads.clear()
        closed.clear()
        permissions.clear()
        spaces.profiles.forEach(engine::clear)
    }

    fun toggleShield(tab: Tab, site: Site) {
        settings.privacy = settings.privacy.toggle(site, tab.retention)
        engine.protect(settings.privacy)
        tab.session.reload()
    }

    fun switch(space: Space) {
        this.space = space
        wakeSelected()
    }

    fun addSpace(name: String, profile: Profile.Named?) = switch(spaces.add(name, profile))

    fun renameSpace(space: Space, name: String) {
        val renamed = spaces.rename(space, name)
        tabs.filter { it.space == space }.forEach { it.space = renamed }
        if (this.space == space) switch(renamed)
    }

    fun removeSpace(space: Space) {
        discard(tabs.filter { it.space == space })
        closed.forget(space.id)
        spaces.remove(space)
        if (this.space == space) switch(spaces.saved.first())
    }

    fun backup(): Backup = Backup(settings.saved(), spaces.saved.toList(), favorites.list.toList())

    fun restore(backup: Backup) {
        settings.restore(backup.settings)
        favorites.restore(backup.favorites)
        backup.spaces.forEach(::merge)
    }

    fun clean(url: String): String = engine.clean(url)

    fun redirect(url: String): String? = settings.focus.redirect(url)

    fun blocksPopup(target: String, opener: String, retention: Retention): Boolean =
        Filter.blocksPopup(target, opener, settings.privacy, retention)

    fun skips(request: String): GeckoResult<Any> {
        val sponsorBlock = settings.sponsorBlock
        val reply = GeckoResult<Any>()
        scope.launch { reply.complete(withContext(Dispatchers.IO) { sponsorBlock.answer(request) }) }
        return reply
    }

    fun dark(url: String, retention: Retention): Boolean = settings.forceDark.on(Site.of(url), retention)

    fun page(url: String, retention: Retention): JSONObject =
        JSONObject().put("kind", "page").put("dark", dark(url, retention)).put("backgroundPlay", settings.backgroundPlay)

    fun resume() {
        foreground = true
        wakeSelected()
    }

    fun background() {
        foreground = false
        if (!settings.backgroundPlay) tabs.forEach { it.media?.controller?.pause() }
    }

    fun forgetPreviews() {
        tabs.forEach(Tab::forgetPreview)
    }

    suspend fun flush() {
        val saved = savedTabs()
        withContext(Dispatchers.IO) {
            tabStore.flush(saved)
            zooms.flush()
            history.flush()
            downloads.flush()
        }
    }

    private fun address(input: String): String = clean(resolve(input, settings.search))

    private fun create(space: Space): Tab = Tab(nextTabId++, space, engine.session(space), this).also { tab ->
        extension?.let(tab::connect)
    }

    private fun place(tab: Tab): Tab {
        tabs.insertAfter(selected[tab.space.id], tab)
        select(tab)
        return tab
    }

    private fun restore(space: Space, saved: SavedTab, index: Int): Tab = create(space).also {
        it.restore(saved)
        tabs.add(index, it)
    }

    private fun wakeSelected() = engine.ready.then { tab?.wake() }

    private fun keepForUndo(tab: Tab) {
        if (tab.saveable) closed.push(ClosedTab(tab.space.id, tab.saved, tabs.indexOf(tab)))
    }

    private fun discard(discarded: List<Tab>) {
        val before = tabs.toList()
        tabs -= discarded.toSet()
        settle(discarded, before)
    }

    private fun settle(removed: List<Tab>, before: List<Tab>) {
        removed.forEach(::end)
        if (tabs.none { it.space == Space.PRIVATE }) endPrivateSession()
        val remaining = tabs.toSet()
        removed.map(Tab::space).distinct().forEach { space -> reselect(space, before, remaining) }
        wakeSelected()
    }

    private fun end(tab: Tab) {
        tab.session.close()
        scope.launch { uploads.clear(tab.id) }
    }

    private fun reselect(space: Space, before: List<Tab>, remaining: Set<Tab>) {
        val lost = selected[space.id]?.takeUnless { it in remaining } ?: return
        val successor = successor(before.filter { it.space == space }, lost, remaining)
        if (successor == null) selected.remove(space.id) else selected[space.id] = successor
    }

    private fun endPrivateSession() {
        privateZooms = zooms.inMemory()
        settings.forgetPrivateChoices()
    }

    private fun savedTabs(): SavedTabs =
        SavedTabs(space.id.takeIf { space.profile is Profile.Named }, spaces.saved.map(::savedSpace))

    private fun savedSpace(space: Space): SavedSpace {
        val kept = if (settings.privacy.clearOnExit) emptyList() else tabs.filter { it.space == space && it.saveable }
        val active = kept.indexOf(selected[space.id]).takeIf { it >= 0 }
        return SavedSpace(space.id, kept.map { it.saved }, active)
    }

    private fun restoreTabs() {
        val saved = tabStore.restore() ?: return
        saved.spaces.forEach(::restoreSpace)
        switch(spaces.saved.find { it.id == saved.space } ?: space)
    }

    private fun merge(backedUp: Space) {
        val existing = spaces.saved.find { it.id == backedUp.id }
        if (existing == null) spaces.restore(backedUp) else renameSpace(existing, backedUp.name)
    }

    private fun restoreSpace(saved: SavedSpace) {
        val space = spaces.saved.find { it.id == saved.id } ?: return
        val restored = saved.tabs.map { restore(space, it, tabs.size) }
        val active = saved.selected?.let(restored::getOrNull) ?: restored.lastOrNull() ?: return
        selected[space.id] = active
    }

    private fun followTabs() {
        scope.launch { snapshotFlow { savedTabs() }.drop(1).collect(tabStore::save) }
        scope.launch { snapshotFlow { tab?.zoom ?: Zoom.DEFAULT }.collect(engine::scaleText) }
    }

    private fun connect(ready: WebExtension) {
        extension = ready
        tabs.forEach { it.connect(ready) }
    }

    private fun followSettings() {
        scope.launch {
            snapshotFlow { settings.privacy }.drop(1).collect { privacy ->
                engine.protect(privacy)
                tabs.forEach { it.session.settings.useTrackingProtection = privacy.trackingProtection }
            }
        }
        scope.launch { snapshotFlow { settings.theme }.drop(1).collect(engine::follow) }
        scope.launch { snapshotFlow { settings.forceDark }.drop(1).collect { tabs.forEach { tab -> tab.darken(dark(tab.url, tab.retention)) } } }
        scope.launch { snapshotFlow { settings.focus }.drop(1).collect(engine::focus) }
        scope.launch { snapshotFlow { settings.backgroundPlay }.drop(1).collect { enabled -> tabs.forEach { it.playInBackground(enabled) } } }
        scope.launch {
            snapshotFlow { settings.backgroundPlay && playing?.media?.playing == true }.filter { it }.collect { Playback.start(context) }
        }
    }
}
