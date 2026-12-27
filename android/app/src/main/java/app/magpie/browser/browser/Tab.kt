package app.magpie.browser.browser

import android.content.pm.ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
import android.content.pm.ActivityInfo.SCREEN_ORIENTATION_USER_LANDSCAPE
import android.os.SystemClock
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import app.magpie.browser.context.image
import app.magpie.browser.external.HandoffAction
import app.magpie.browser.external.Navigation
import app.magpie.browser.external.PendingAppLink
import app.magpie.browser.external.decideHandoff
import app.magpie.browser.external.fallback
import app.magpie.browser.external.leavesBrowser
import app.magpie.browser.favicon.Origin
import app.magpie.browser.media.Media
import app.magpie.browser.media.videoRatio
import app.magpie.browser.password.Submission
import app.magpie.browser.permission.Requests
import app.magpie.browser.prompt.Prompts
import app.magpie.browser.space.Space
import app.magpie.browser.space.ordinary
import app.magpie.browser.storage.Retention
import app.magpie.browser.theme.bare
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import org.mozilla.geckoview.AllowOrDeny
import org.mozilla.geckoview.GeckoResult
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoSession.ContentDelegate.ContextElement
import org.mozilla.geckoview.GeckoSession.NavigationDelegate.LoadRequest
import org.mozilla.geckoview.GeckoSession.PermissionDelegate.ContentPermission
import org.mozilla.geckoview.GeckoSession.ProgressDelegate.SecurityInformation
import org.mozilla.geckoview.GeckoSessionSettings
import org.mozilla.geckoview.GeckoView
import org.mozilla.geckoview.MediaSession
import org.mozilla.geckoview.WebExtension
import org.mozilla.geckoview.WebRequestError
import org.mozilla.geckoview.WebResponse

const val PROGRESS_DONE = 100

private const val TOP_LEVEL = GeckoSession.HistoryDelegate.VISIT_TOP_LEVEL
private const val PASSING_VISIT =
    GeckoSession.HistoryDelegate.VISIT_REDIRECT_SOURCE or
        GeckoSession.HistoryDelegate.VISIT_REDIRECT_SOURCE_PERMANENT or
        GeckoSession.HistoryDelegate.VISIT_UNRECOVERABLE_ERROR

private fun worthRemembering(flags: Int): Boolean = flags and TOP_LEVEL != 0 && flags and PASSING_VISIT == 0

private fun strings(array: JSONArray): List<String> = (0 until array.length()).map(array::getString)

class Tab(
    val id: Long,
    space: Space,
    val session: GeckoSession,
    private val browser: Browser,
    val origin: TabOrigin = TabOrigin.User,
) :
    StripTab,
    SwitcherTab,
    GeckoSession.NavigationDelegate,
    GeckoSession.ProgressDelegate,
    GeckoSession.ContentDelegate,
    GeckoSession.HistoryDelegate,
    MediaSession.Delegate,
    WebExtension.MessageDelegate,
    WebExtension.PortDelegate {

    internal var failure by mutableStateOf<LoadFailure?>(null); private set
    private var exceptionPage: GeckoResult<String>? = null
    override var space by mutableStateOf(space)
    private var lastActiveAt by mutableStateOf(System.currentTimeMillis())
    override var pinned by mutableStateOf(false)
    override var url by mutableStateOf(""); private set
    override var title by mutableStateOf(""); private set
    private var connectionSecure by mutableStateOf(false)
    val secure get() = failure == null && connectionSecure
    var progress by mutableIntStateOf(PROGRESS_DONE); private set
    var canGoBack by mutableStateOf(false); private set
    var canGoForward by mutableStateOf(false); private set
    var preview by mutableStateOf<ImageBitmap?>(null); private set
    var zoom by mutableStateOf(Zoom.DEFAULT); private set
    var media by mutableStateOf<Media?>(null); private set
    var fullScreen by mutableStateOf(false); private set
    var desktop by mutableStateOf(false); private set
    var inReaderMode by mutableStateOf(false); private set
    var pageLoadId by mutableIntStateOf(0); private set
    var held by mutableStateOf<ContextElement?>(null); private set
    var dormant by mutableStateOf(false); private set
    var appLink by mutableStateOf<PendingAppLink?>(null); private set
    var loginField by mutableStateOf(false); private set
    var key: String = UUID.randomUUID().toString(); private set
    var adopted: Boolean = false; private set
    internal var video by mutableStateOf(videoRatio(0, 0)); private set
    private var port by mutableStateOf<WebExtension.Port?>(null)
    internal var selecting by mutableStateOf(false); private set
    internal var selections by mutableStateOf(emptyList<String>()); private set
    internal var blocked by mutableStateOf(""); private set
    private val location = TabLocation()
    private val revival = Revival()

    val retention = if (space.ordinary) Retention.Disk else Retention.Memory
    private val remembered = retention == Retention.Disk
    private val zooms = if (remembered) browser.zooms else browser.privateZooms
    private val hidden = if (remembered) browser.hidden else browser.privateHidden
    private val pageOrigin get() = port?.sender?.url?.let(Origin::of)
    internal val canHide get() = pageOrigin != null && pageOrigin == Origin.of(url) && failure == null && !inReaderMode
    val prompts = Prompts { browser.locked }
    val permissions = Requests(browser.permissions.takeIf { remembered })

    init {
        session.navigationDelegate = this
        session.progressDelegate = this
        session.contentDelegate = this
        session.mediaSessionDelegate = this
        session.promptDelegate = prompts
        session.permissionDelegate = permissions
        if (remembered) session.historyDelegate = this
    }

    val blank: Boolean get() = isBlankUrl(url)
    override val untouched: Boolean get() = blank && !adopted && !pinned && !canGoBack && !canGoForward && pageLoadId == 0

    val label: String get() = title.ifBlank { bare(url).ifBlank { "New tab" } }

    val orientation: Int
        get() = if (fullScreen && video.width >= video.height) SCREEN_ORIENTATION_USER_LANDSCAPE else SCREEN_ORIENTATION_UNSPECIFIED

    val saved: SavedTab get() = SavedTab(url, title, pinned, key, lastActiveAt)

    fun touch() {
        lastActiveAt = System.currentTimeMillis()
    }

    private val shown: Boolean get() = browser.tab == this && browser.foreground

    private fun syncUrl() {
        url = location.current
    }

    internal fun clearFailure() {
        failure = null
        exceptionPage?.complete(null)
        exceptionPage = null
    }

    fun leaveError() {
        clearFailure()
        if (!location.cancelLoad()) return browser.close(this)
        syncUrl()
        session.stop()
    }

    fun proceed() {
        if (failure?.canProceed != true) return
        val page = exceptionPage ?: return
        exceptionPage = null
        failure = null
        page.complete("data:text/html,%3Cscript%3Edocument.reloadWithHttpsOnlyException()%3C/script%3E")
    }

    fun load(address: String) {
        clearFailure()
        location.startLoad(address)
        syncUrl()
        if (dormant) wake() else session.loadUri(address)
    }

    fun reload() {
        clearFailure()
        if (dormant) return wake()
        val pending = location.reloadTarget()
        if (pending != null) session.loadUri(pending) else session.reload()
    }

    fun restore(saved: SavedTab) {
        if (saved.key.isNotBlank()) key = saved.key
        location.restore(saved.url)
        syncUrl()
        title = saved.title
        pinned = saved.pinned
        if (saved.lastActiveAt > 0) lastActiveAt = saved.lastActiveAt
        dormant = true
    }

    fun prepareAdopt(uri: String) {
        adopted = true
        if (!isBlankUrl(uri)) {
            location.startLoad(uri)
            syncUrl()
        }
    }

    fun wake() {
        if (!dormant) return
        dormant = false
        val target = location.prepareWake()
        syncUrl()
        if (!session.isOpen) session.open(browser.engine.runtime)
        if (target != null) session.loadUri(target)
    }

    fun toggleDesktop() {
        desktop = !desktop
        session.settings.userAgentMode =
            if (desktop) GeckoSessionSettings.USER_AGENT_MODE_DESKTOP else GeckoSessionSettings.USER_AGENT_MODE_MOBILE
        session.settings.viewportMode =
            if (desktop) GeckoSessionSettings.VIEWPORT_MODE_DESKTOP else GeckoSessionSettings.VIEWPORT_MODE_MOBILE
        session.reload()
    }

    suspend fun capture(view: GeckoView) {
        if (blank || failure != null || view.session != session) return
        val bitmap = snapshotBitmap(view) ?: return
        if (blank || failure != null) return
        preview = bitmap.asImageBitmap()
        if (remembered && this in browser.tabs) {
            withContext(Dispatchers.IO) { browser.thumbnails.save(key, bitmap) }
        }
    }

    suspend fun loadPreview() {
        if (!remembered || preview != null || blank) return
        val loaded = withContext(Dispatchers.IO) { browser.thumbnails.load(key) } ?: return
        if (preview == null && !blank) preview = loaded
    }

    fun copyPreviewFrom(other: Tab) {
        preview = other.preview
    }

    fun forgetPreview() {
        preview = null
    }

    fun connect(extension: WebExtension) = session.webExtensionController.setMessageDelegate(extension, this, NATIVE_APP)

    internal fun hasHidden(origin: Origin) = hidden.at(origin).isNotEmpty()

    internal val hiding get() = selecting || (canHide && pageOrigin?.let(hidden::active) == true)

    internal fun toggleHiding() {
        val origin = pageOrigin ?: return
        if (!canHide) return
        if (selecting || !hasHidden(origin)) return selectItems(!selecting)
        hidden.pause(origin, hidden.active(origin))
        refreshOrigin(origin)
    }

    internal fun refreshHidden() {
        val origin = pageOrigin ?: return
        val rules = if (hidden.active(origin)) hidden.at(origin) else emptyList()
        selections = selections.filter { it in rules }
        send(JSONObject().put("kind", "hidden").put("rules", JSONArray(rules)).put("selecting", selecting))
    }

    private fun refreshOrigin(origin: Origin) {
        browser.tabs.filter { it.retention == retention && it.pageOrigin == origin }.forEach(Tab::refreshHidden)
    }

    internal fun selectItems(enabled: Boolean) {
        selecting = enabled && canHide
        selections = emptyList()
        val origin = pageOrigin ?: return
        if (selecting) hidden.pause(origin, false)
        refreshOrigin(origin)
    }

    private fun hideItem(selector: String) {
        val origin = pageOrigin ?: return
        if (!selecting || !canHide || !hidden.hide(origin, selector)) return
        selections = selections + selector
        refreshOrigin(origin)
    }

    internal fun undoHidden() {
        val origin = pageOrigin ?: return
        val last = selections.lastOrNull() ?: return
        hidden.undo(origin, last)
        refreshOrigin(origin)
    }

    internal fun resetHidden(origin: Origin) {
        hidden.reset(origin)
        refreshOrigin(origin)
    }

    internal fun refreshCosmetics() {
        val origin = pageOrigin ?: return
        val categories = browser.settings.privacy.cosmetics(origin, retention)
        send(JSONObject().put("kind", "cosmetics").put("categories", JSONArray(categories)))
    }

    internal fun requestBreakdown() = send(JSONObject().put("kind", "breakdown"))

    fun toggleReader() {
        inReaderMode = !inReaderMode
        send(JSONObject().put("kind", "reader"))
    }

    fun exitReader() {
        if (!inReaderMode) return
        toggleReader()
    }

    fun setReaderStyle(font: String, size: Int) = send(
        JSONObject().put("kind", "reader_style").put("font", font).put("size", size),
    )

    fun darken(enabled: Boolean) = send(JSONObject().put("kind", "dark").put("enabled", enabled))

    fun playInBackground(enabled: Boolean) = send(JSONObject().put("kind", "background").put("enabled", enabled))

    fun zoom(step: Step) {
        zoom = zoom.step(step)
        zooms.set(url, zoom)
    }

    fun clearHeld() {
        held = null
    }

    fun openAppLink() {
        val pending = appLink ?: return
        appLink = null
        leave(pending.uri, pending.app.packageName)
    }

    fun dismissAppLink() {
        appLink = null
    }

    fun leaveLoginField() {
        loginField = false
    }

    fun fill(username: String, password: String) = send(
        JSONObject()
            .put("kind", "fill")
            .put("page", url)
            .put("username", username)
            .put("password", password),
    )

    fun fillNewPassword(password: String) = send(
        JSONObject()
            .put("kind", "new_password")
            .put("page", url)
            .put("password", password),
    )

    private fun send(message: JSONObject) {
        port?.postMessage(message)
    }


    private fun leave(uri: String, packageName: String? = null) {
        if (browser.apps.open(uri, packageName)) return
        val web = fallback(uri) ?: return browser.apps.unavailable()
        session.loadUri(browser.clean(web))
    }

    private fun handOff(request: LoadRequest) {
        val navigation = Navigation(userGesture = request.hasUserGesture, typed = request.isDirectNavigation)
        val handler = browser.apps.resolve(request.uri)
        when (val action = decideHandoff(request.uri, navigation, handler, shown)) {
            is HandoffAction.Open -> leave(action.uri, action.packageName)
            is HandoffAction.Confirm -> appLink = appLink ?: action.link
            is HandoffAction.Fallback -> session.loadUri(browser.clean(action.url))
            HandoffAction.Ignore -> Unit
        }
    }

    private fun forgetPage() {
        clearFailure()
        progress = PROGRESS_DONE
        fullScreen = false
        inReaderMode = false
        video = videoRatio(0, 0)
        media = null
        held = null
        appLink = null
        loginField = false
        port = null
        selecting = false
        prompts.clear()
        permissions.clear()
    }

    private fun end() {
        browser.detachSession(this)
        dormant = true
        forgetPage()
        val presence = if (shown) Presence.Shown else Presence.Hidden
        when (revival.ended(SystemClock.elapsedRealtime(), presence)) {
            Revive.Now -> wake()
            Revive.WhenShown -> Unit
        }
    }

    private fun replace(address: String) {
        session.load(GeckoSession.Loader().uri(address).flags(GeckoSession.LOAD_FLAGS_REPLACE_HISTORY))
    }

    override fun onLocationChange(
        session: GeckoSession,
        url: String?,
        perms: MutableList<ContentPermission>,
        hasUserGesture: Boolean,
    ) {
        if (failure != null || !location.onLocationChange(url)) return
        inReaderMode = false
        syncUrl()
        zoom = zooms.of(this.url)
        browser.redirect(this.url)?.let(::replace)
    }

    override fun onCanGoBack(session: GeckoSession, canGoBack: Boolean) {
        this.canGoBack = canGoBack
    }

    override fun onCanGoForward(session: GeckoSession, canGoForward: Boolean) {
        this.canGoForward = canGoForward
    }

    override fun onLoadError(session: GeckoSession, uri: String?, error: WebRequestError): GeckoResult<String>? {
        val address = uri ?: url
        if (isBlankUrl(address)) return null
        clearFailure()
        val problem = LoadFailure(address, classify(error.code))
        location.startLoad(address)
        syncUrl()
        if (selecting) selectItems(false)
        forgetPreview()
        progress = PROGRESS_DONE
        failure = problem
        if (!problem.canProceed) return null
        return GeckoResult<String>().also { exceptionPage = it }
    }

    override fun onLoadRequest(session: GeckoSession, request: LoadRequest): GeckoResult<AllowOrDeny> {
        if (!leavesBrowser(request.uri)) return GeckoResult.allow()
        if (!browser.locked) handOff(request)
        return GeckoResult.deny()
    }

    override fun onNewSession(session: GeckoSession, uri: String): GeckoResult<GeckoSession>? =
        if (browser.blocksPopup(uri, url, retention)) null else browser.adopt(space, uri, openerTabId = id)?.let { GeckoResult.fromValue(it.session) }

    override fun onPageStart(session: GeckoSession, url: String) {
        clearFailure()
        inReaderMode = false
        pageLoadId++
        loginField = false
        prompts.newPage()
    }

    override fun onPageStop(session: GeckoSession, success: Boolean) {
        pageLoadId++
        if (success && !blank && shown) browser.scheduleCapture(this)
    }

    override fun onProgressChange(session: GeckoSession, progress: Int) {
        this.progress = progress
    }

    override fun onSecurityChange(session: GeckoSession, securityInfo: SecurityInformation) {
        connectionSecure = securityInfo.isSecure
    }

    override fun onTitleChange(session: GeckoSession, title: String?) {
        this.title = title.orEmpty()
        if (remembered && !blank) browser.history.title(url, this.title)
    }

    override fun onCloseRequest(session: GeckoSession) = browser.close(this)

    override fun onFullScreen(session: GeckoSession, fullScreen: Boolean) {
        this.fullScreen = fullScreen
    }

    override fun onContextMenu(session: GeckoSession, screenX: Int, screenY: Int, element: ContextElement) {
        if (browser.locked) return
        if (element.linkUri != null || element.image() != null) held = element
    }

    override fun onCrash(session: GeckoSession) = end()

    override fun onKill(session: GeckoSession) = end()

    override fun onExternalResponse(session: GeckoSession, response: WebResponse) = browser.downloads.save(response, retention)

    override fun onVisited(session: GeckoSession, url: String, lastVisitedURL: String?, flags: Int): GeckoResult<Boolean> {
        val kept = worthRemembering(flags)
        if (kept) browser.history.record(url)
        return GeckoResult.fromValue(kept)
    }

    override fun onActivated(session: GeckoSession, mediaSession: MediaSession) {
        media = Media(mediaSession)
    }

    override fun onDeactivated(session: GeckoSession, mediaSession: MediaSession) {
        media = null
    }

    override fun onMetadata(session: GeckoSession, mediaSession: MediaSession, meta: MediaSession.Metadata) {
        media = media?.copy(title = meta.title.orEmpty(), artist = meta.artist.orEmpty())
    }

    override fun onPlay(session: GeckoSession, mediaSession: MediaSession) {
        media = media?.copy(playing = true)
    }

    override fun onPause(session: GeckoSession, mediaSession: MediaSession) {
        media = media?.copy(playing = false)
    }

    override fun onStop(session: GeckoSession, mediaSession: MediaSession) {
        media = media?.copy(playing = false)
    }

    override fun onFullscreen(
        session: GeckoSession,
        mediaSession: MediaSession,
        enabled: Boolean,
        meta: MediaSession.ElementMetadata?,
    ) {
        video = if (enabled && meta != null) videoRatio(meta.width, meta.height) else videoRatio(0, 0)
    }

    override fun onMessage(nativeApp: String, message: Any, sender: WebExtension.MessageSender): GeckoResult<Any> =
        browser.skips(message.toString())

    override fun onConnect(port: WebExtension.Port) {
        this.port = port
        selections = emptyList()
        selecting = false
        blocked = ""
        port.setDelegate(this)
        port.postMessage(browser.page(port.sender.url, retention))
        refreshCosmetics()
        refreshHidden()
    }

    override fun onPortMessage(message: Any, port: WebExtension.Port) {
        if (this.port != port) return
        val json = message as? JSONObject ?: return
        when (json.optString("kind")) {
            "hide" -> hideItem(json.optString("selector"))
            "breakdown" -> blocked = listOf("scripts", "images", "frames", "other", "banners", "annoyances").mapNotNull { type ->
                json.optInt(type).takeIf { it > 0 }?.let { "$type: $it" }
            }.joinToString(" · ").ifEmpty { "No requests blocked" }
            "icons" -> browser.favicons.learn(json.getString("page"), strings(json.getJSONArray("urls")), retention)
            "login_field" -> loginField = json.getBoolean("focused")
            "submitted" -> if (!browser.locked) browser.autofill.submitted(Submission(url, json.getString("username"), json.getString("password")))
            "reader_state" -> inReaderMode = json.optBoolean("active")
        }
    }

    override fun onDisconnect(port: WebExtension.Port) {
        if (this.port != port) return
        this.port = null
        selecting = false
        selections = emptyList()
    }
}
