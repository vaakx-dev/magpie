package app.magpie.browser

import android.app.Application
import android.os.Build
import app.magpie.browser.browser.Browser
import app.magpie.browser.core.MagpieCore
import java.io.File

private const val COMMAND_LINE = "/proc/self/cmdline"

class Magpie : Application() {
    val browser by lazy { Browser(this) }

    override fun onCreate() {
        super.onCreate()
        if (processName() != packageName) return
        if (MagpieCore.loaded) MagpieCore.init(filesDir.absolutePath)
    }

    private fun processName(): String =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) getProcessName() else File(COMMAND_LINE).readText().substringBefore(Char(0))
}
