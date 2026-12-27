package app.magpie.browser.blueprint

import app.magpie.browser.menu.Layout
import app.magpie.browser.privacy.ShieldPreset
import app.magpie.browser.privacy.TrackingProtection
import app.magpie.browser.settings.HomeAction
import app.magpie.browser.settings.SearchEngine
import app.magpie.browser.settings.Settings
import app.magpie.browser.settings.ThemeMode

internal data class Shield(val ads: Boolean, val tracking: TrackingProtection, val banners: Boolean) {
    val preset get() = ShieldPreset.matching(ads, tracking)
}

internal data class Customization(
    val layout: Layout,
    val theme: ThemeMode,
    val dark: Boolean,
    val favorites: Boolean,
    val recent: Boolean,
    val actions: Set<HomeAction>,
    val search: SearchEngine,
    val shield: Shield,
) {
    constructor(settings: Settings) : this(
        settings.layout, settings.theme, settings.forceDark.enabled, settings.homeFavorites, settings.homeRecent,
        settings.homeActions, settings.search.engine, settings.privacy.run { Shield(adBlock, trackingLevel, cookieBanners) },
    )

    fun changes(previous: Customization): String = buildList {
        if (layout.floatingBar != previous.layout.floatingBar) add("Floating address bar: ${if (layout.floatingBar) "on" else "off"}")
        if (layout.copy(floatingBar = previous.layout.floatingBar) != previous.layout) add("Toolbar and menu: ${layout.placement.label}, ${layout.presentation.label}")
        if (theme != previous.theme) add("Theme: ${theme.label}")
        if (dark != previous.dark) add("Force dark: ${if (dark) "on" else "off"}")
        if (favorites != previous.favorites || recent != previous.recent || actions != previous.actions) add("Home sections and shortcuts")
        if (search != previous.search) add("Search: ${search.label}")
        if (shield != previous.shield) add("Magpie Shield: ${shield.preset?.name}")
    }.joinToString("\n")

    fun applyTo(settings: Settings) = settings.updateTogether {
        settings.layout = layout
        settings.theme = theme
        settings.forceDark = settings.forceDark.copy(enabled = dark)
        settings.homeFavorites = favorites
        settings.homeRecent = recent
        settings.homeActions = actions
        settings.search = settings.search.copy(engine = search)
        settings.privacy = settings.privacy.copy(adBlock = shield.ads, trackingLevel = shield.tracking, cookieBanners = shield.banners)
    }
}
