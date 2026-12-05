package app.magpie.browser

import android.app.UiModeManager
import android.content.ComponentCallbacks2
import android.content.Intent
import android.content.pm.ActivityInfo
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
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.graphics.toArgb
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import app.magpie.browser.address.link
import app.magpie.browser.browser.BrowserScreen
import app.magpie.browser.favicon.LocalFavicons
import app.magpie.browser.privacy.LocalSecrecy
import app.magpie.browser.privacy.Secrecy
import app.magpie.browser.privacy.Secret
import app.magpie.browser.settings.ThemeMode
import app.magpie.browser.space.Profile
import app.magpie.browser.theme.LocalToast
import app.magpie.browser.theme.MagpieTheme
import app.magpie.browser.theme.dark
import app.magpie.browser.theme.frame
import kotlinx.coroutines.launch

private val NIGHT_MODES = mapOf(
    ThemeMode.System to UiModeManager.MODE_NIGHT_AUTO,
    ThemeMode.Light to UiModeManager.MODE_NIGHT_NO,
    ThemeMode.Dark to UiModeManager.MODE_NIGHT_YES,
)

class MainActivity : ComponentActivity() {
    private val browser get() = (application as Magpie).browser
    private val secrecy by lazy { Secrecy(window) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        paintWindow(browser.settings.theme.dark(systemDark()))
        if (savedInstanceState == null) openLink(intent)
        setContent {
            MagpieTheme(browser.settings.theme) {
                SystemBars()
                FullScreen()
                CompositionLocalProvider(LocalFavicons provides browser.favicons, LocalSecrecy provides secrecy, LocalToast provides browser.toast) {
                    if (browser.space.profile == Profile.Private) Secret()
                    BrowserScreen(browser)
                }
            }
        }
    }

    override fun onStart() {
        super.onStart()
        browser.resume()
    }

    override fun onStop() {
        super.onStop()
        browser.background()
        browser.scope.launch { browser.flush() }
    }

    override fun onDestroy() {
        super.onDestroy()
        if (isFinishing) browser.exit()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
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

    private fun systemDark(): Boolean =
        resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES

    private fun paintWindow(dark: Boolean) {
        val style = if (dark) SystemBarStyle.dark(Color.TRANSPARENT) else SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
        enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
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
        LaunchedEffect(dark) { paintWindow(dark) }
        LaunchedEffect(mode) { startInTheme(mode) }
    }

    @Composable
    private fun FullScreen() {
        val tab = browser.tab
        val fullScreen = tab?.fullScreen == true
        val orientation = tab?.orientation ?: ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
        LaunchedEffect(fullScreen) {
            val bars = WindowCompat.getInsetsController(window, window.decorView)
            bars.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            if (fullScreen) bars.hide(WindowInsetsCompat.Type.systemBars()) else bars.show(WindowInsetsCompat.Type.systemBars())
        }
        LaunchedEffect(orientation) { requestedOrientation = orientation }
    }

    private fun openLink(intent: Intent) {
        link(intent.action, intent.dataString)?.let(browser::openLink)
    }
}
