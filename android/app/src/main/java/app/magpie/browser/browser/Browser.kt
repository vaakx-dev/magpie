package app.magpie.browser.browser

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import app.magpie.browser.address.Incoming
import app.magpie.browser.address.resolve
import app.magpie.browser.backup.Backup
import app.magpie.browser.download.Downloads
import app.magpie.browser.context.Peek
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
import app.magpie.browser.site.HiddenItems
import app.magpie.browser.site.Site
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import app.magpie.browser.space.Spaces
import app.magpie.browser.space.ordinary
import app.magpie.browser.storage.JsonFile
import app.magpie.browser.storage.Retention
import app.magpie.browser.theme.Toast
import app.magpie.browser.update.Updates
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import org.mozilla.geckoview.GeckoResult
import org.mozilla.geckoview.GeckoView
import org.mozilla.geckoview.WebExtension

private const val PREFERENCES = "magpie"
private const val TAB_LOCK = "tabLock"
private const val TABS_FILE = "tabs.json"
private const val ZOOMS_FILE = "text-zoom.json"
private const val PAGE_ZOOMS_FILE = "zoom.json"
private const val HISTORY_FILE = "history.json"
private const val CAPTURE_SETTLE_MS = 150L

interface StripTab {
    val space: Space
    val pinned: Boolean
    val untouched: Boolean
}

internal fun <T : StripTab> List<T>.inSpace(space: Space): List<T> = filter { it.space == space }.sortedByDescending { it.pinned }

internal fun <T : StripTab> List<T>.reusableBlank(current: T?): T? =
    current?.takeIf { it in this && it.untouched } ?: firstOrNull { it.untouched }

private val Tab.saveable: Boolean get() = space.ordinary && !blank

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
    internal val hidden = HiddenItems(JsonFile(context, "hidden-items.json", scope))
    internal val privateHidden = HiddenItems()
    val permissions = Permissions(preferences)
    val apps = Apps(context, toast)
    val engine = Engine(context, settings, scope)
    val updates = Updates(context, scope, settings, beforeInstall = ::flush)

    private val allTabs = mutableStateListOf<Tab>()
    val tabs: List<Tab> get() = allTabs
    internal var lock by mutableStateOf(TabLock.restore(preferences.getString(TAB_LOCK, null)))
        private set
    val locked get() = lock.active
    var space by mutableStateOf(spaces.saved.first())
        private set
    private var lastOrdinaryId by mutableStateOf(space.id)
    val ordinarySpace: Space get() = spaces.saved.firstOrNull { it.id == lastOrdinaryId } ?: spaces.saved.first()
    private val selected = mutableStateMapOf<String, Tab>()
    val closed = ClosedTabs()
    val archive = ArchivedTabs()
    val thumbnails = ThumbnailStore(context)
    private val tabStore = TabStore(JsonFile(context, TABS_FILE, scope))
    private var extension: WebExtension? = null
    private var pageView: GeckoView? = null
    private var scheduledCapture: Job? = null
    var foreground = false
        private set
    private var nextTabId = 0L

    val tab: Tab? get() = selected[space.id]?.takeIf { lock.visible(it.id) }

    val spaceTabs: List<Tab> get() = tabs.inSpace(space)

    internal data class TabRequest(val id: Long, val typing: Boolean)

    internal var request by mutableStateOf<TabRequest?>(null)
        private set

    internal fun consumeRequest() {
        request = null
    }

    val playing: Tab? get() = tabs.find { it.media?.playing == true } ?: tabs.find { it.media != null }

    val hasPrivateTabs: Boolean get() = tabs.any { it.space.profile == Profile.Private }

    init {
        scope.launch { history.load() }
        engine.install(::connect)
        if (settings.privacy.clearOnExit) clearBrowsingData()
        restoreTabs()
        followTabs()
        followSettings()
        updates.checkIfDue()
    }

    internal fun lockTab(target: Tab, pin: String?) {
        if (target !== tab || target.blank || locked) return
        val next = lock.lock(target.id, pin)
        if (!next.active || !preferences.edit().putString(TAB_LOCK, next.token).commit()) {
            toast.show("Could not lock this tab")
            return
        }
        request = null
        lock = next
    }

    internal fun deviceResult(expected: TabLock, confirmed: Boolean) {
        if (expected === lock) authenticate(lock.deviceResult(confirmed))
    }

    internal fun enterPin(pin: String, now: Long) = authenticate(lock.enter(pin, now))

    private fun authenticate(next: TabLock) {
        if (lock === next || !locked) return
        if (!next.active && !preferences.edit().remove(TAB_LOCK).commit()) return
        lock = next
        if (!locked) wakeSelected()
    }

    fun load(input: String) {
        if (input.isBlank()) return
        navigate(resolve(input, settings.search))
    }

    fun navigate(url: String) {
        if (locked) return
        (tab ?: open())?.load(clean(url))
    }

    fun openInNewTab(input: String) {
        open()?.load(address(input))
    }

    fun open(space: Space = this.space): Tab? {
        if (locked) return null
        return place(create(space)).also { it.session.open(engine.runtime) }
    }

    fun openPrivate(): Tab? = open(Space.PRIVATE)

    fun openInBackground(space: Space, url: String): Tab? {
        if (locked) return null
        val tab = create(space)
        allTabs.insertAfter(selected[space.id], tab)
        if (selected[space.id] == null) selected[space.id] = tab
        tab.session.open(engine.runtime)
        tab.load(clean(url))
        saveTabs()
        return tab
    }

    fun adopt(space: Space, uri: String = "", openerTabId: Long? = null): Tab? {
        if (locked) return null
        val origin = openerTabId?.let(TabOrigin::Opener) ?: TabOrigin.User
        return place(create(space, origin).also { it.prepareAdopt(uri) })
    }

    private fun openLink(address: String) {
        val target = ordinarySpace
        val tab = create(target, TabOrigin.External).also { it.restore(SavedTab(clean(address), "")) }
        request = TabRequest(place(tab).id, typing = false)
        saveTabs()
    }

    internal fun openIncoming(incoming: Incoming): Peek? {
        when (val request = lock.accepts(incoming)) {
            null -> return null
            is Incoming.QuickSheet -> return Peek(space, clean(request.url))
            is Incoming.Url -> openLink(request.url)
            is Incoming.Query -> openLink(address(request.text))
            is Incoming.Launch -> {
                val target = if (request.privately) Space.PRIVATE else ordinarySpace
                val created = open(target) ?: return null
                this.request = TabRequest(created.id, request.typing)
            }
        }
        return null
    }

    fun promote(space: Space, url: String) {
        val tab = open(space) ?: return
        tab.load(url)
        request = TabRequest(tab.id, typing = false)
    }

    fun select(tab: Tab) {
        if (locked) return
        val previous = this.tab
        if (previous != null && previous != tab) {
            previous.touch()
            previous.session.exitFullScreen()
            captureActive()
        }
        selected[tab.space.id] = tab
        switch(tab.space)
    }

    fun close(tab: Tab) = close(listOf(tab))

    fun togglePin(tab: Tab) {
        if (locked) return
        tab.pinned = !tab.pinned
    }

    fun moveToSpace(tab: Tab, target: Space) {
        if (locked) return
        if (tab.space == target || tab.space == Space.PRIVATE || target == Space.PRIVATE) return
        val source = tab.space
        val before = tabs.toList()
        if (source.profile == target.profile) {
            tab.space = target
            selected[target.id] = tab
            reselect(source, before, tabs.filter { it.space == source }.toSet())
            saveTabs()
            return
        }
        val moved = restore(target, tab.saved, tabs.size).also { it.copyPreviewFrom(tab) }
        selected[target.id] = moved
        allTabs -= tab
        settle(listOf(tab), before)
        saveTabs()
    }

    fun close(closing: List<Tab>) {
        if (locked) return
        val active = closing.distinct().filter { it in tabs }
        if (active.isEmpty()) return
        val before = tabs.toList()
        val saveable = active.filter { it.saveable }.sortedBy(before::indexOf)
        val closedEntries = saveable.map { ClosedTab(it.space.id, it.saved, before.indexOf(it)) }
        if (closedEntries.isNotEmpty()) {
            val activeTab = this.tab?.takeIf { it.space.ordinary }
                ?: saveable.firstOrNull { selected[it.space.id] == it }
                ?: saveable.last()
            keepForUndo(ClosedBatch(closedEntries, activeTab.key, activeTab.space.id))
        }
        allTabs -= active.toSet()
        settle(active, before)
        if (space.profile is Profile.Named && tab == null && active.any { it.space == space }) {
            request = open()?.let { TabRequest(it.id, typing = true) }
        }
        saveTabs()
        if (closedEntries.isNotEmpty()) {
            val label = if (closedEntries.size == 1) "Tab closed" else "${closedEntries.size} tabs closed"
            toast.show(label, actionLabel = "Undo", onAction = ::undo)
        }
    }

    fun closeToOpener(tab: Tab, openerTabId: Long) {
        if (locked) return
        if (tab !in tabs) return
        val opener = tabs.find { it.id == openerTabId && it != tab }
        discard(listOf(tab))
        if (opener != null) {
            select(opener)
            saveTabs()
        }
    }

    fun closeQuietly(tab: Tab) {
        if (locked) return
        if (tab !in tabs) return
        discard(listOf(tab))
    }

    fun restoreArchived(entry: ArchivedTab) {
        if (locked) return
        val target = spaces.saved.find { it.id == entry.space } ?: return
        val saved = archive.take(entry, System.currentTimeMillis()) ?: return
        select(restore(target, saved, tabs.size))
        saveTabs()
    }

    fun undo() {
        if (locked) return
        closed.recent.firstOrNull()?.let { restoreClosed(it, RestoreFocus.Previous) }
    }

    fun reopen(batch: ClosedBatch) {
        restoreClosed(batch, RestoreFocus.Restored)
    }

    private fun restoreClosed(batch: ClosedBatch, focus: RestoreFocus) {
        if (locked || closed.take(batch) == null) return
        val restored = mutableListOf<Pair<ClosedTab, Tab>>()
        batch.tabs.sortedBy(ClosedTab::index).forEach { entry ->
            val targetSpace = spaces.saved.find { it.id == entry.space } ?: return@forEach
            val tab = restore(targetSpace, entry.tab, entry.index.coerceIn(0, tabs.size))
            scope.launch { tab.loadPreview() }
            restored += entry to tab
        }
        if (restored.isEmpty()) return
        restored.forEach { (entry, tab) ->
            if (selected[entry.space] == null) selected[entry.space] = tab
        }
        val primary = batch.primaryTab(restored, tabs, focus, { it.space.id }, { it.key }) ?: return
        select(primary)
        saveTabs()
    }

    fun closePrivateTabs() {
        if (locked) return
        val privateTabs = tabs.filter { it.space.profile == Profile.Private }
        if (privateTabs.isNotEmpty()) discard(privateTabs)
        if (space.profile == Profile.Private) switch(ordinarySpace)
    }

    fun openFromStrip() {
        if (locked) return
        when (val blank = spaceTabs.reusableBlank(tab)) {
            null -> open()
            tab -> request = TabRequest(blank.id, typing = true)
            else -> select(blank)
        }
    }

    fun exit() {
        if (locked) return
        val plan = exitPlan(settings.privacy.clearOnExit)
        if (plan.closePrivateTabs) closePrivateTabs()
        if (plan.clearBrowsingData) clearBrowsingData()
    }

    fun clearBrowsingData() {
        history.clear()
        favicons.clear()
        downloads.clear()
        closed.clear()
        archive.clear()
        tabStore.flush(savedTabs())
        permissions.clear()
        hidden.clear()
        privateHidden.clear()
        settings.privacy = settings.privacy.copy(bannerOverrides = app.magpie.browser.site.Choices())
        tabs.forEach(Tab::refreshHidden)
        forgetPreviews()
        scope.launch(Dispatchers.IO) { thumbnails.clear() }
        spaces.profiles.forEach(engine::clear)
    }

    fun toggleShield(tab: Tab, site: Site) {
        settings.privacy = settings.privacy.toggle(site, tab.retention)
        engine.protect(settings.privacy)
        tab.session.reload()
    }

    fun switch(space: Space) {
        if (locked) return
        if (this.space != space) tab?.touch()
        if (space.ordinary) lastOrdinaryId = space.id
        this.space = space
        tab?.touch()
        wakeSelected()
    }

    fun addSpace(name: String, profile: Profile.Named?) {
        if (!locked) switch(spaces.add(name, profile))
    }

    fun renameSpace(space: Space, name: String) {
        if (locked) return
        val renamed = spaces.rename(space, name)
        tabs.filter { it.space == space }.forEach { it.space = renamed }
        if (this.space == space) switch(renamed)
    }

    fun removeSpace(space: Space) {
        if (locked) return
        discard(tabs.filter { it.space == space })
        closed.forget(space.id).forEach { deleteThumbnail(it.tab.key) }
        archive.forget(space.id)
        spaces.remove(space)
        if (this.space == space) switch(spaces.saved.first())
        saveTabs()
    }

    fun backup(): Backup = Backup(settings.saved(), spaces.saved.toList(), favorites.list.toList())

    fun restore(backup: Backup) {
        if (locked) return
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
        JSONObject()
            .put("kind", "page")
            .put("dark", dark(url, retention))
            .put("backgroundPlay", settings.backgroundPlay)
            .put("readerFont", settings.readerFont.wire)
            .put("readerSize", settings.readerSize.px)

    private fun archiveInactive() {
        if (locked) return
        val interval = settings.autoArchive
        if (interval == AutoArchive.Never || settings.privacy.clearOnExit) return
        val now = System.currentTimeMillis()
        val stale = tabs.filter { it.saveable && archive.archive(it.space, it.saved, interval, now) }
        if (stale.isNotEmpty()) discard(stale)
    }

    fun resume() {
        archiveInactive()
        foreground = true
        tab?.touch()
        wakeSelected()
    }

    fun background() {
        tab?.touch()
        foreground = false
        if (!settings.backgroundPlay) tabs.forEach { it.media?.controller?.pause() }
    }

    fun attachView(view: GeckoView?) {
        pageView = view
    }

    fun detachSession(tab: Tab) {
        val view = pageView ?: return
        if (view.session == tab.session) view.releaseSession()
    }

    fun captureActive(): Job? {
        val current = tab ?: return null
        val view = pageView ?: return null
        if (current.blank || view.session != current.session) return null
        scheduledCapture?.cancel()
        return scope.launch(start = CoroutineStart.UNDISPATCHED) { current.capture(view) }
    }

    fun scheduleCapture(target: Tab) {
        scheduledCapture?.cancel()
        scheduledCapture = scope.launch {
            delay(CAPTURE_SETTLE_MS)
            val view = pageView ?: return@launch
            if (tab == target && foreground && !target.blank && view.session == target.session) {
                target.capture(view)
            }
        }
    }

    fun saveTabs() = tabStore.save(savedTabs())

    fun forgetPreviews() {
        tabs.forEach(Tab::forgetPreview)
    }

    suspend fun flush() {
        val saved = savedTabs()
        withContext(Dispatchers.IO) {
            tabStore.flush(saved)
            zooms.flush()
            hidden.flush()
            history.flush()
            downloads.flush()
        }
    }

    private fun address(input: String): String = clean(resolve(input, settings.search))

    private fun create(space: Space, origin: TabOrigin = TabOrigin.User): Tab =
        Tab(nextTabId++, space, engine.session(space), this, origin).also { tab ->
            extension?.let(tab::connect)
        }

    private fun place(tab: Tab): Tab {
        allTabs.insertAfter(selected[tab.space.id], tab)
        select(tab)
        return tab
    }

    private fun restore(space: Space, saved: SavedTab, index: Int): Tab = create(space).also {
        it.restore(saved)
        allTabs.add(index, it)
    }

    private fun wakeSelected() = engine.ready.then { tab?.wake() }

    private fun keepForUndo(batch: ClosedBatch) {
        closed.push(batch).forEach { deleteThumbnail(it.tab.key) }
    }

    private fun discard(discarded: List<Tab>) {
        val before = tabs.toList()
        allTabs -= discarded.toSet()
        settle(discarded, before)
        saveTabs()
    }

    private fun settle(removed: List<Tab>, before: List<Tab>) {
        removed.forEach(::end)
        if (tabs.none { it.space == Space.PRIVATE }) endPrivateSession()
        val remaining = tabs.toSet()
        val previous = tab
        removed.map(Tab::space).distinct().forEach { space -> reselect(space, before, remaining) }
        if (tab != previous) tab?.touch()
        wakeSelected()
    }

    private fun end(tab: Tab) {
        detachSession(tab)
        tab.clearFailure()
        tab.session.close()
        scope.launch { uploads.clear(tab.id) }
        if (tab.retention == Retention.Disk && !closed.containsKey(tab.key)) {
            deleteThumbnail(tab.key)
        }
    }

    private fun deleteThumbnail(key: String) {
        if (key.isNotEmpty() && tabs.none { it.key == key }) {
            scope.launch(Dispatchers.IO) { thumbnails.delete(key) }
        }
    }

    private fun reselect(space: Space, before: List<Tab>, remaining: Set<Tab>) {
        val lost = selected[space.id]?.takeUnless { it in remaining } ?: return
        val successor = successor(before.filter { it.space == space }, lost, remaining)
        if (successor == null) selected.remove(space.id) else selected[space.id] = successor
    }

    private fun endPrivateSession() {
        privateZooms = zooms.inMemory()
        privateHidden.clear()
        settings.forgetPrivateChoices()
    }

    private fun savedTabs(): SavedTabs =
        SavedTabs(space.id.takeIf { space.ordinary }, spaces.saved.map(::savedSpace), if (settings.privacy.clearOnExit) emptyList() else archive.items)

    private fun savedSpace(space: Space): SavedSpace {
        val kept = tabs.filter { it.space == space && it.saveable }
        val active = kept.indexOf(selected[space.id]).takeIf { it >= 0 }
        return SavedSpace(space.id, kept.map { it.saved }, active)
    }

    private fun restoreTabs() {
        val saved = tabStore.restore() ?: return
        if (settings.privacy.clearOnExit) return
        archive.load(saved.archive, spaces.saved)
        saved.spaces.forEach(::restoreSpace)
        space = spaces.saved.find { it.id == saved.space } ?: space
        archiveInactive()
        val keep = tabs.filter { it.retention == Retention.Disk }.mapTo(mutableSetOf(), Tab::key)
        scope.launch(Dispatchers.IO) { thumbnails.prune(keep) }
        tabs.forEach { tab -> scope.launch { tab.loadPreview() } }
        switch(space)
    }

    private fun merge(backedUp: Space) {
        val existing = spaces.saved.find { it.id == backedUp.id }
        if (existing == null) spaces.restore(backedUp) else renameSpace(existing, backedUp.name)
    }

    private fun restoreSpace(saved: SavedSpace) {
        val space = spaces.saved.find { it.id == saved.id } ?: return
        val restored = saved.tabs.filterNot { isBlankUrl(it.url) }.map { restore(space, it, tabs.size) }
        val active = saved.selected?.let(restored::getOrNull) ?: restored.lastOrNull() ?: return
        selected[space.id] = active
    }

    private fun followTabs() {
        scope.launch { snapshotFlow { savedTabs() }.collect(tabStore::save) }
        scope.launch { snapshotFlow { tab?.zoom ?: Zoom.DEFAULT }.collect(engine::scaleText) }
    }

    private fun connect(ready: WebExtension) {
        extension = ready
        tabs.forEach { it.connect(ready) }
    }

    private fun followSettings() {
        scope.launch {
            var previousRules = settings.privacy.customRules
            snapshotFlow { settings.privacy }.drop(1).collect { privacy ->
                engine.protect(privacy)
                tabs.forEach {
                    it.session.settings.useTrackingProtection = privacy.trackingProtection
                    it.refreshCosmetics()
                }
                if (privacy.customRules != previousRules) {
                    previousRules = privacy.customRules
                    engine.rebuildFilters(privacy)
                }
            }
        }
        scope.launch {
            snapshotFlow { settings.readerFont to settings.readerSize }.drop(1).collect { (font, size) ->
                tabs.forEach { it.setReaderStyle(font.wire, size.px) }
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
