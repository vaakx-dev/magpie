package app.magpie.browser

import android.app.UiModeManager
import android.content.ComponentCallbacks2
import android.content.Intent
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.toArgb
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import app.magpie.browser.address.incoming
import app.magpie.browser.browser.BrowserScreen
import app.magpie.browser.context.Peek
import app.magpie.browser.context.QuickSheet
import app.magpie.browser.favicon.LocalFavicons
import app.magpie.browser.media.pictureParams
import app.magpie.browser.privacy.LocalSecrecy
import app.magpie.browser.privacy.Secrecy
import app.magpie.browser.privacy.Secret
import app.magpie.browser.report.CaptureSource
import app.magpie.browser.report.ReportOverlay
import app.magpie.browser.report.Reporter
import app.magpie.browser.report.ShakeListener
import app.magpie.browser.report.captureScreenshot
import app.magpie.browser.settings.ThemeMode
import app.magpie.browser.space.Profile
import app.magpie.browser.theme.LocalToast
import app.magpie.browser.theme.MagpieTheme
import app.magpie.browser.theme.dark
import app.magpie.browser.theme.frame
import kotlinx.coroutines.launch
import org.mozilla.geckoview.GeckoView

private val NIGHT_MODES = mapOf(
    ThemeMode.System to UiModeManager.MODE_NIGHT_AUTO,
    ThemeMode.Light to UiModeManager.MODE_NIGHT_NO,
    ThemeMode.Dark to UiModeManager.MODE_NIGHT_YES,
)

internal fun shouldEnterPictureInPicture(fullScreen: Boolean, playing: Boolean): Boolean = fullScreen && playing

class MainActivity : ComponentActivity() {
    private val browser get() = (application as Magpie).browser
    private val secrecy by lazy { Secrecy(window) }
    private val reporter = Reporter()
    private val shakeListener by lazy { ShakeListener(this, ::onDeviceShake) }
    private var quickSheet by mutableStateOf<Peek?>(null)
    private var activePageView: GeckoView? = null
    private var pageVisible = false
    private var capturingReport = false
    private var resumed = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        paintWindow(browser.settings.theme.dark(systemDark()))
        if (savedInstanceState == null) openLink(intent)
        setContent {
            MagpieTheme(browser.settings.theme) {
                SystemBars()
                FullScreen()
                LaunchedEffect(browser.settings.shakeToReport, reporter.active) { syncShakeListener() }
                CompositionLocalProvider(LocalFavicons provides browser.favicons, LocalSecrecy provides secrecy, LocalToast provides browser.toast) {
                    if (browser.space.profile == Profile.Private) Secret()
                    BrowserScreen(
                        browser,
                        onPageView = { activePageView = it },
                        onPageVisible = { pageVisible = it },
                        onLeaveApp = { moveTaskToBack(true) },
                    )
                    quickSheet?.let { preview ->
                        QuickSheet(browser, preview) { leave ->
                            if (quickSheet === preview) {
                                quickSheet = null
                                if (leave) moveTaskToBack(true)
                            }
                        }
                    }
                    ReportOverlay(reporter, browser.settings)
                }
            }
        }
    }

    override fun onStart() {
        super.onStart()
        browser.resume()
    }

    override fun onResume() {
        super.onResume()
        resumed = true
        syncShakeListener()
    }

    override fun onPause() {
        super.onPause()
        resumed = false
        shakeListener.stop()
        browser.saveTabs()
    }

    override fun onUserLeaveHint() {
        super.onUserLeaveHint()
        val tab = browser.tab
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S && shouldEnterPictureInPicture(tab?.fullScreen == true, tab?.media?.playing == true) &&
            packageManager.hasSystemFeature(PackageManager.FEATURE_PICTURE_IN_PICTURE)
        ) {
            runCatching { enterPictureInPictureMode(pictureParams(tab, false)) }
        }
    }

    override fun onStop() {
        super.onStop()
        browser.captureActive()
        browser.background()
        browser.scope.launch { browser.flush() }
    }

    override fun onDestroy() {
        super.onDestroy()
        reporter.dismiss()
        if (isFinishing) browser.exit()
    }

    private fun syncShakeListener() {
        if (resumed && browser.settings.shakeToReport && !reporter.active) {
            shakeListener.start()
        } else {
            shakeListener.stop()
        }
    }

    private fun onDeviceShake() {
        if (!resumed || !browser.settings.shakeToReport || reporter.active || capturingReport) return
        capturingReport = true
        shakeListener.stop()
        val source = if (secrecy.active || browser.space.profile == Profile.Private) CaptureSource.PageOnly else CaptureSource.Window
        val pageView = activePageView
        val compositePage = pageVisible
        browser.scope.launch {
            try {
                val bitmap = captureScreenshot(window, pageView, source, compositePage)
                if (isDestroyed || isFinishing) {
                    bitmap?.recycle()
                    return@launch
                }
                reporter.trigger(bitmap)
            } finally {
                capturingReport = false
                syncShakeListener()
            }
        }
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        paintWindow(browser.settings.theme.dark(systemDark(newConfig)))
        browser.engine.runtime.configurationChanged(newConfig)
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        if (level >= ComponentCallbacks2.TRIM_MEMORY_BACKGROUND) browser.forgetPreviews()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        openLink(intent)
    }

    private fun systemDark(config: Configuration = resources.configuration): Boolean =
        config.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES

    private fun paintWindow(dark: Boolean) {
        val style = if (dark) SystemBarStyle.dark(Color.TRANSPARENT) else SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
        enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
        val bars = WindowCompat.getInsetsController(window, window.decorView)
        bars.isAppearanceLightStatusBars = !dark
        bars.isAppearanceLightNavigationBars = !dark
        window.setBackgroundDrawable(ColorDrawable(frame(dark).toArgb()))
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isStatusBarContrastEnforced = false
            window.isNavigationBarContrastEnforced = false
        }
    }

    private fun startInTheme(mode: ThemeMode) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
        getSystemService(UiModeManager::class.java).setApplicationNightMode(NIGHT_MODES.getValue(mode))
    }

    @Composable
    private fun SystemBars() {
        val mode = browser.settings.theme
        val dark = mode.dark()
        DisposableEffect(dark) {
            paintWindow(dark)
            onDispose {}
        }
        LaunchedEffect(mode) { startInTheme(mode) }
    }

    @Composable
    private fun FullScreen() {
        val tab = browser.tab
        val fullScreen = tab?.fullScreen == true
        val pipEligible = shouldEnterPictureInPicture(fullScreen, tab?.media?.playing == true)
        val orientation = tab?.orientation ?: ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
        LaunchedEffect(fullScreen) {
            val bars = WindowCompat.getInsetsController(window, window.decorView)
            bars.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            if (fullScreen) bars.hide(WindowInsetsCompat.Type.systemBars()) else bars.show(WindowInsetsCompat.Type.systemBars())
        }
        LaunchedEffect(tab, tab?.video, tab?.media?.playing, pipEligible) {
            if ((Build.VERSION.SDK_INT >= Build.VERSION_CODES.S || isInPictureInPictureMode) &&
                packageManager.hasSystemFeature(PackageManager.FEATURE_PICTURE_IN_PICTURE)
            ) {
                runCatching {
                    setPictureInPictureParams(pictureParams(tab, pipEligible))
                }
            }
        }
        LaunchedEffect(orientation) { requestedOrientation = orientation }
    }

    private fun openLink(intent: Intent) {
        if (browser.locked) return
        val received = incoming(
            action = intent.action,
            data = intent.dataString,
            sharedText = intent.getStringExtra(Intent.EXTRA_TEXT),
            processText = intent.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString(),
            quickSheet = browser.settings.quickSheet,
        ) ?: return
        quickSheet = browser.openIncoming(received)
    }
}
