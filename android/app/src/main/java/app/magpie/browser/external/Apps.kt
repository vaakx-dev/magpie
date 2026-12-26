package app.magpie.browser.external

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ResolveInfo
import android.net.Uri
import android.os.Build
import app.magpie.browser.theme.Toast
import java.net.URISyntaxException

private const val BROWSER_PROBE_URL = "https://example.com/"

data class ExternalApp(val label: String, val packageName: String)

internal fun pickNonBrowserApp(
    candidates: List<ExternalApp>,
    browserPackages: Set<String>,
    selfPackage: String,
): ExternalApp? = candidates.firstOrNull { app ->
    app.packageName != selfPackage &&
        app.packageName !in browserPackages &&
        app.label.isNotBlank()
}

private fun PackageManager.queryHandlers(intent: Intent, flags: Int): List<ResolveInfo> =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        queryIntentActivities(intent, PackageManager.ResolveInfoFlags.of(flags.toLong()))
    } else {
        @Suppress("DEPRECATION")
        queryIntentActivities(intent, flags)
    }

class Apps(private val context: Context, private val toast: Toast) {
    fun resolve(uri: String): ExternalApp? {
        val target = intent(uri) ?: return null
        val pm = context.packageManager
        val browsers = browserPackages(pm)
        val candidates = pm.queryHandlers(target, PackageManager.MATCH_DEFAULT_ONLY)
            .mapNotNull { info -> externalApp(pm, info) }
        return pickNonBrowserApp(candidates, browsers, context.packageName)
    }

    fun resolveWebApp(uri: String): ExternalApp? {
        if (!isWebUrl(uri)) return null
        return resolve(uri)
    }

    fun open(uri: String, packageName: String? = null): Boolean {
        val target = intent(uri) ?: return false
        if (packageName != null) target.`package` = packageName
        return try {
            context.startActivity(target)
            true
        } catch (missing: ActivityNotFoundException) {
            false
        } catch (forbidden: SecurityException) {
            false
        }
    }

    fun unavailable() = toast.show("No app can open this link")

    private fun browserPackages(pm: PackageManager): Set<String> {
        val probe = Intent(Intent.ACTION_VIEW, Uri.parse(BROWSER_PROBE_URL)).addCategory(Intent.CATEGORY_BROWSABLE)
        return pm.queryHandlers(probe, PackageManager.MATCH_ALL)
            .mapNotNull { it.activityInfo?.packageName }
            .toSet()
    }

    private fun externalApp(pm: PackageManager, info: ResolveInfo): ExternalApp? {
        val activity = info.activityInfo ?: return null
        if (!activity.exported) return null
        val label = info.loadLabel(pm)?.toString()?.trim().orEmpty()
        return ExternalApp(label = label, packageName = activity.packageName)
    }

    private fun parsed(uri: String): Intent? {
        if (!appIntent(uri)) return Intent(Intent.ACTION_VIEW, Uri.parse(uri))
        return try {
            Intent.parseUri(uri, Intent.URI_INTENT_SCHEME)
        } catch (malformed: URISyntaxException) {
            null
        }
    }

    private fun intent(uri: String): Intent? {
        val intent = parsed(uri) ?: return null
        if (intent.`package` == context.packageName) return null
        return intent.apply {
            component = null
            selector = null
            flags = Intent.FLAG_ACTIVITY_NEW_TASK
            addCategory(Intent.CATEGORY_BROWSABLE)
        }
    }
}
