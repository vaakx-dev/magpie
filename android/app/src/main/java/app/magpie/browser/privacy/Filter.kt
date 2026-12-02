package app.magpie.browser.privacy

import app.magpie.browser.core.MagpieCore
import app.magpie.browser.site.Site
import app.magpie.browser.storage.Retention
import java.io.File

object Filter {
    fun clean(url: String, privacy: Privacy): String {
        if (!MagpieCore.loaded) return url
        return MagpieCore.cleanUrl(url, privacy.stripTracking) ?: url
    }

    fun cachedSnapshot(dataDir: File): ByteArray? =
        if (MagpieCore.loaded) MagpieCore.cachedFilters(dataDir.absolutePath) else null

    fun refreshedSnapshot(dataDir: File): ByteArray? =
        if (MagpieCore.loaded) MagpieCore.refreshedFilters(dataDir.absolutePath) else null

    fun blocksPopup(target: String, opener: String, privacy: Privacy, retention: Retention): Boolean {
        val site = Site.of(opener) ?: return false
        return MagpieCore.loaded && privacy.blocksAdsOn(site, retention) && MagpieCore.blocksPopup(target, opener)
    }
}
