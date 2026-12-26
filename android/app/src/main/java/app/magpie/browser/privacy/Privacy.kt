package app.magpie.browser.privacy

import app.magpie.browser.site.Choices
import app.magpie.browser.site.Site
import app.magpie.browser.storage.Retention
import org.json.JSONArray
import org.json.JSONObject

enum class TrackingProtection(val label: String, val detail: String) {
    Off("Off", "Does not block trackers"),
    Standard("Standard", "Blocks trackers, fingerprinters and cryptominers while keeping sites working"),
    Strict("Strict", "Stronger blocking including social and cross-site trackers; may break some sites"),
}

enum class ReferrerPolicy(val label: String, val wire: String, val detail: String) {
    Default("Default", "default", "Uses the browser's normal referrer behavior"),
    OriginOnly("Origin only", "origin", "Sends only the site's origin (no path) to other domains"),
    StripCrossOrigin("Strip cross-origin", "strip", "Drops the Referer header when navigating to another domain"),
}

enum class ShieldPreset(val ads: Boolean, val tracking: TrackingProtection, val detail: String) {
    Off(false, TrackingProtection.Off, "No ad or tracker blocking"),
    Light(true, TrackingProtection.Off, "Block ads with filter lists only"),
    Strong(true, TrackingProtection.Standard, "Block ads and known trackers"),
    Aggressive(true, TrackingProtection.Strict, "Block ads and cross-site trackers. Some sites may break."),
}

data class Privacy(
    val adBlock: Boolean = true,
    val stripTracking: Boolean = true,
    val trackingLevel: TrackingProtection = TrackingProtection.Standard,
    val referrerPolicy: ReferrerPolicy = ReferrerPolicy.Default,
    val httpsOnly: Boolean = false,
    val globalPrivacyControl: Boolean = true,
    val clearOnExit: Boolean = false,
    val pausedSites: Choices<Unit> = Choices(),
    val customRules: List<String> = emptyList(),
) {
    val preset: ShieldPreset? get() = ShieldPreset.entries.find { it.ads == adBlock && it.tracking == trackingLevel }

    fun withPreset(preset: ShieldPreset) = copy(adBlock = preset.ads, trackingLevel = preset.tracking)

    val trackingProtection: Boolean get() = trackingLevel != TrackingProtection.Off

    fun paused(site: Site, retention: Retention): Boolean = pausedSites.of(site, retention) != null

    fun blocksAdsOn(site: Site, retention: Retention): Boolean = adBlock && !paused(site, retention)

    fun toggle(site: Site, retention: Retention): Privacy =
        if (paused(site, retention)) resume(site, retention) else copy(pausedSites = pausedSites.with(site, Unit, retention))

    fun resume(site: Site, retention: Retention): Privacy = copy(pausedSites = pausedSites.with(site, null, retention))

    fun forgetPrivate(): Privacy = copy(pausedSites = pausedSites.forgetMemory())

    fun addCustomRule(rule: String): Privacy {
        val trimmed = rule.trim()
        if (trimmed.isEmpty() || trimmed in customRules) return this
        return copy(customRules = customRules + trimmed)
    }

    fun removeCustomRule(rule: String): Privacy = copy(customRules = customRules.filterNot { it == rule })

    fun customFiltersJson(): String =
        JSONObject()
            .put("rules", JSONArray(customRules))
            .put("subscriptions", JSONArray())
            .toString()
}
