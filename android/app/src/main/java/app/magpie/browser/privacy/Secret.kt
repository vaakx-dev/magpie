package app.magpie.browser.privacy

import android.view.Window
import android.view.WindowManager.LayoutParams.FLAG_SECURE
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.staticCompositionLocalOf

class Secrecy(private val window: Window) {
    private var holders = 0

    val active: Boolean get() = holders > 0

    fun hold() {
        if (holders++ == 0) window.addFlags(FLAG_SECURE)
    }

    fun release() {
        if (--holders == 0) window.clearFlags(FLAG_SECURE)
    }
}

val LocalSecrecy = staticCompositionLocalOf<Secrecy> { error("Secrecy is not provided") }

@Composable
fun Secret() {
    val secrecy = LocalSecrecy.current
    DisposableEffect(secrecy) {
        secrecy.hold()
        onDispose(secrecy::release)
    }
}
