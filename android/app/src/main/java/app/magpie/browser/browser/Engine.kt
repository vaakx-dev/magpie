package app.magpie.browser.browser

import android.content.Context
import android.util.Log
import app.magpie.browser.core.MagpieCore
import app.magpie.browser.focus.Focus
import app.magpie.browser.privacy.Filter
import app.magpie.browser.privacy.Privacy
import app.magpie.browser.privacy.TrackingProtection
import app.magpie.browser.settings.Settings
import app.magpie.browser.settings.ThemeMode
import app.magpie.browser.site.Site
import app.magpie.browser.space.Profile
import app.magpie.browser.space.Space
import app.magpie.browser.storage.Retention
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import org.mozilla.geckoview.ContentBlocking
import org.mozilla.geckoview.GeckoResult
import org.mozilla.geckoview.GeckoRuntime
import org.mozilla.geckoview.GeckoRuntimeSettings
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoSessionSettings
import org.mozilla.geckoview.StorageController
import org.mozilla.geckoview.WebExtension
import java.io.File
import java.util.Base64

const val NATIVE_APP = "magpie"

private const val EXTENSION_URL = "resource://android/assets/extension/"
private const val EXTENSION_ID = "magpie@magpie.app"
private const val STARTUP_TIMEOUT_MS = 1500L
private const val INSTALL_ATTEMPTS = 5
private const val INSTALL_RETRY_MS = 2_000L
private const val LOG_TAG = "Engine"
private const val CLEAN = "clean"
private const val COOKIES = ContentBlocking.CookieBehavior.ACCEPT_FIRST_PARTY_AND_ISOLATE_OTHERS

private val COLOR_SCHEMES = mapOf(
    ThemeMode.System to GeckoRuntimeSettings.COLOR_SCHEME_SYSTEM,
    ThemeMode.Light to GeckoRuntimeSettings.COLOR_SCHEME_LIGHT,
    ThemeMode.Dark to GeckoRuntimeSettings.COLOR_SCHEME_DARK,
)

private const val STANDARD_ANTI_TRACKING =
    ContentBlocking.AntiTracking.DEFAULT or
        ContentBlocking.AntiTracking.CRYPTOMINING or
        ContentBlocking.AntiTracking.FINGERPRINTING

internal fun antiTracking(privacy: Privacy): Int = when (privacy.trackingLevel) {
    TrackingProtection.Off -> ContentBlocking.AntiTracking.NONE
    TrackingProtection.Standard -> STANDARD_ANTI_TRACKING
    TrackingProtection.Strict -> ContentBlocking.AntiTracking.STRICT
}

internal fun protectionLevel(privacy: Privacy): Int = when (privacy.trackingLevel) {
    TrackingProtection.Off -> ContentBlocking.EtpLevel.NONE
    TrackingProtection.Standard -> ContentBlocking.EtpLevel.DEFAULT
    TrackingProtection.Strict -> ContentBlocking.EtpLevel.STRICT
}

internal fun allowBaselineExceptions(privacy: Privacy): Boolean =
    privacy.trackingLevel == TrackingProtection.Standard

private fun contentBlocking(privacy: Privacy): ContentBlocking.Settings =
    ContentBlocking.Settings.Builder()
        .antiTracking(antiTracking(privacy))
        .enhancedTrackingProtectionLevel(protectionLevel(privacy))
        .allowListBaselineTrackingProtection(allowBaselineExceptions(privacy))
        .strictSocialTrackingProtection(privacy.trackingLevel == TrackingProtection.Strict)
        .cookieBehavior(COOKIES)
        .cookieBehaviorPrivateMode(COOKIES)
        .safeBrowsing(ContentBlocking.SafeBrowsing.DEFAULT)
        .build()

private fun insecureConnections(privacy: Privacy): Int =
    if (privacy.httpsOnly) GeckoRuntimeSettings.HTTPS_ONLY else GeckoRuntimeSettings.ALLOW_ALL

internal fun runtimeSettings(settings: Settings): GeckoRuntimeSettings =
    GeckoRuntimeSettings.Builder()
        .contentBlocking(contentBlocking(settings.privacy))
        .preferredColorScheme(COLOR_SCHEMES.getValue(settings.theme))
        .allowInsecureConnections(insecureConnections(settings.privacy))
        .globalPrivacyControlEnabled(settings.privacy.globalPrivacyControl)
        .inputAutoZoomEnabled(false)
        .build()

private fun pausedNames(privacy: Privacy, retention: Retention): JSONArray =
    JSONArray(privacy.pausedSites.sites(retention).map(Site::name))

private fun blockingMessage(privacy: Privacy): JSONObject =
    JSONObject()
        .put("kind", "blocking")
        .put("enabled", privacy.adBlock)
        .put("referrerPolicy", privacy.referrerPolicy.wire)
        .put("paused", pausedNames(privacy, Retention.Disk))
        .put("privatePaused", pausedNames(privacy, Retention.Memory))

private fun focusMessage(focus: Focus): JSONObject =
    JSONObject().put("kind", "focus").put("script", focus.script()).put("update", focus.update())

private fun sponsorBlockMessage(): JSONObject =
    JSONObject().put("kind", "sponsorblock").put("script", if (MagpieCore.loaded) MagpieCore.sponsorBlockScript() else null)

private fun snapshotMessage(snapshot: ByteArray): JSONObject =
    JSONObject().put("kind", "snapshot").put("snapshot", Base64.getEncoder().encodeToString(snapshot))

class Engine(context: Context, private val settings: Settings, private val scope: CoroutineScope) :
    WebExtension.MessageDelegate,
    WebExtension.PortDelegate {

    private val dataDir = context.filesDir
    private var blocker: WebExtension.Port? = null
    val ready = Gate().apply { openWithin(scope, STARTUP_TIMEOUT_MS) }

    val runtime: GeckoRuntime = GeckoRuntime.create(context, runtimeSettings(settings))

    fun session(space: Space): GeckoSession {
        val builder = GeckoSessionSettings.Builder().useTrackingProtection(settings.privacy.trackingProtection)
        when (val profile = space.profile) {
            is Profile.Named -> builder.contextId(profile.id)
            Profile.Private -> builder.usePrivateMode(true)
        }
        return GeckoSession(builder.build())
    }

    fun install(onReady: (WebExtension) -> Unit) = install(onReady, attempt = 1)

    fun clean(url: String): String = Filter.clean(settings.focus.redirect(url) ?: url, settings.privacy)

    private fun install(onReady: (WebExtension) -> Unit, attempt: Int) {
        val controller = runtime.webExtensionController
        controller.ensureBuiltIn(EXTENSION_URL, EXTENSION_ID)
            .then { extension -> controller.setAllowedInPrivateBrowsing(checkNotNull(extension), true) }
            .accept({ extension ->
                val ready = checkNotNull(extension)
                ready.setMessageDelegate(this, NATIVE_APP)
                onReady(ready)
            }, { error -> retryInstall(onReady, attempt, error) })
    }

    private fun retryInstall(onReady: (WebExtension) -> Unit, attempt: Int, error: Throwable?) {
        Log.e(LOG_TAG, "Built-in extension failed to install (attempt $attempt of $INSTALL_ATTEMPTS)", error)
        if (attempt >= INSTALL_ATTEMPTS) return
        scope.launch {
            delay(INSTALL_RETRY_MS * attempt)
            install(onReady, attempt + 1)
        }
    }

    fun protect(privacy: Privacy) {
        runtime.settings.contentBlocking
            .setAntiTracking(antiTracking(privacy))
            .setEnhancedTrackingProtectionLevel(protectionLevel(privacy))
            .setAllowListBaselineTrackingProtection(allowBaselineExceptions(privacy))
            .setStrictSocialTrackingProtection(privacy.trackingLevel == TrackingProtection.Strict)
        runtime.settings
            .setAllowInsecureConnections(insecureConnections(privacy))
            .setGlobalPrivacyControl(privacy.globalPrivacyControl)
        blocker?.postMessage(blockingMessage(privacy))
    }

    fun rebuildFilters(privacy: Privacy) {
        scope.launch {
            val rebuilt = snapshot { Filter.rebuiltSnapshot(it, privacy) } ?: return@launch
            send(rebuilt)
        }
    }

    fun focus(focus: Focus) {
        blocker?.postMessage(focusMessage(focus))
    }

    fun follow(theme: ThemeMode) {
        runtime.settings.preferredColorScheme = COLOR_SCHEMES.getValue(theme)
    }

    fun scaleText(zoom: Zoom) {
        runtime.settings.fontSizeFactor = zoom.factor.toFloat()
    }

    fun clear(profile: Profile.Named) {
        runtime.storageController.clearDataForSessionContext(profile.id)
    }

    fun clear(site: Site) {
        runtime.storageController.clearDataFromHost(site.name, StorageController.ClearFlags.ALL)
    }

    private suspend fun snapshot(load: (File) -> ByteArray?): ByteArray? = withContext(Dispatchers.IO) { load(dataDir) }

    private suspend fun send(snapshot: ByteArray) {
        val message = withContext(Dispatchers.Default) { snapshotMessage(snapshot) }
        blocker?.postMessage(message)
    }

    private suspend fun sendFilters() {
        val cached = snapshot(Filter::cachedSnapshot)
        cached?.let { send(it) }
        val refreshed = snapshot { Filter.refreshedSnapshot(it, settings.privacy) } ?: return
        if (!refreshed.contentEquals(cached)) send(refreshed)
    }

    override fun onConnect(port: WebExtension.Port) {
        blocker = port
        port.setDelegate(this)
        port.postMessage(blockingMessage(settings.privacy))
        port.postMessage(focusMessage(settings.focus))
        port.postMessage(sponsorBlockMessage())
        scope.launch { sendFilters() }
    }

    override fun onMessage(nativeApp: String, message: Any, sender: WebExtension.MessageSender): GeckoResult<Any>? {
        val request = message as? JSONObject ?: return null
        if (request.optString("kind") != CLEAN) return null
        return GeckoResult.fromValue(clean(request.getString("url")))
    }

    override fun onPortMessage(message: Any, port: WebExtension.Port) {
        if ((message as? JSONObject)?.optString("kind") == "ready") ready.open()
    }

    override fun onDisconnect(port: WebExtension.Port) {
        if (blocker == port) blocker = null
    }
}
