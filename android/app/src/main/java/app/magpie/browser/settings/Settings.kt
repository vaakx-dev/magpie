package app.magpie.browser.settings

import android.content.SharedPreferences
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.core.content.edit
import app.magpie.browser.browser.AutoArchive
import app.magpie.browser.browser.SwitcherView
import app.magpie.browser.dark.ForceDark
import app.magpie.browser.favicon.Origin
import app.magpie.browser.focus.Distraction
import app.magpie.browser.focus.Focus
import app.magpie.browser.onboarding.ONBOARDING_DONE
import app.magpie.browser.onboarding.onboarded
import app.magpie.browser.password.Characters
import app.magpie.browser.password.LENGTHS
import app.magpie.browser.password.Recipe
import app.magpie.browser.password.Service
import app.magpie.browser.password.WORD_COUNTS
import app.magpie.browser.privacy.Privacy
import app.magpie.browser.privacy.ReferrerPolicy
import app.magpie.browser.privacy.ShieldPreset
import app.magpie.browser.privacy.TrackingProtection
import app.magpie.browser.site.Choices
import app.magpie.browser.site.Site
import app.magpie.browser.sponsorblock.SponsorBlock
import app.magpie.browser.storage.Retention
import app.magpie.browser.update.Channel
import kotlin.properties.ReadWriteProperty
import kotlin.reflect.KProperty

enum class HomeAction(val label: String) { History("History"), Downloads("Downloads"), Bookmarks("Bookmarks"), PrivateTab("Private Tab") }

enum class ThemeMode(val label: String) { System("System"), Light("Light"), Dark("Dark") }

enum class MenuStyle(val label: String) {
    Sheet("Sheet"),
    Popup("Popup"),
}

enum class MenuSide(val label: String) {
    Left("Left"),
    Right("Right");

    val placement: String get() = "Menu on the ${label.lowercase()}"
}

enum class Edge(val label: String, val towardPage: String) {
    Top("Top", "down"),
    Bottom("Bottom", "up"),
}

enum class ReaderFont(val label: String, val wire: String) {
    Serif("Serif", "serif"),
    Sans("Sans-serif", "sans"),
    Mono("Monospace", "mono"),
}

enum class ReaderSize(val label: String, val px: Int) {
    Small("Small", 16),
    Medium("Medium", 18),
    Large("Large", 22),
    ExtraLarge("XL", 26),
}

sealed interface Preference {
    data class Text(val text: String) : Preference

    data class Switch(val on: Boolean) : Preference

    data class Texts(val texts: Set<String>) : Preference
}

private class Stored<T>(private val read: () -> T, private val save: (T) -> Unit) : ReadWriteProperty<Any?, T> {
    private var state by mutableStateOf(read())

    fun reload() {
        state = read()
    }

    override fun getValue(thisRef: Any?, property: KProperty<*>): T = state

    override fun setValue(thisRef: Any?, property: KProperty<*>, value: T) {
        state = value
        save(value)
    }
}

private const val THEME = "theme"
private const val SEARCH_ENGINE = "search_engine"
private const val CUSTOM_SEARCH = "custom_search"
private const val SEARCH_SUGGESTIONS = "search_suggestions"
private const val LOCAL_FIRST = "local_first"
private const val HOME_FAVORITES = "home_favorites"
private const val HOME_RECENT = "home_recent"
private const val HOME_ACTIONS = "home_actions"
private const val COOKIE_BANNERS = "cookie_banners"
private const val BANNER_OVERRIDES = "banner_overrides"
private const val AD_BLOCK = "ad_block"
private const val STRIP_TRACKING = "strip_tracking"
private const val TRACKING_PROTECTION = "tracking_protection"
private const val TRACKING_PROTECTION_LEVEL = "tracking_protection_level"
private const val REFERRER_POLICY = "referrer_policy"
private const val CUSTOM_SHIELD_RULES = "custom_shield_rules"
private const val HTTPS_ONLY = "https_only"
private const val GLOBAL_PRIVACY_CONTROL = "global_privacy_control"
private const val CLEAR_ON_EXIT = "clear_on_exit"
private const val PAUSED_SITES = "paused_sites"
private const val FORCE_DARK = "force_dark"
private const val FORCE_DARK_SITES = "force_dark_sites"
private const val READER_FONT = "reader_font"
private const val READER_SIZE = "reader_size"
private const val LAYOUT = "browser_layout"
private const val MENU_STYLE = "menu_style"
private const val AUTO_ARCHIVE = "auto_archive"
private const val SWITCHER_VIEW = "switcher_view"
private const val MENU_SIDE = "menu_side"
private const val ADDRESS_BAR = "address_bar"
private const val QUICK_SHEET = "quick_sheet"
private const val SWIPE_TABS = "swipe_tabs"
private const val SHAKE_TO_REPORT = "shake_to_report"
private const val REPORT_DIAGNOSTICS = "report_diagnostics"
private const val BACKGROUND_PLAY = "background_play"
private const val AUTO_UPDATE = "auto_update"
private const val UPDATE_CHANNEL = "update_channel"
private const val PASSWORD_SERVICE = "password_service"
private const val SPONSORBLOCK = "sponsorblock"
private const val NEVER_SAVE_SITES = "never_save_sites"
private const val GENERATOR_STYLE = "generator_style"
private const val GENERATOR_LENGTH = "generator_length"
private const val GENERATOR_CHARACTERS = "generator_characters"
private const val GENERATOR_WORDS = "generator_words"
private const val GENERATOR_CAPITALIZE = "generator_capitalize"
private const val GENERATOR_NUMBER = "generator_number"

private val KEYS = setOf(
    THEME,
    SEARCH_ENGINE,
    CUSTOM_SEARCH,
    SEARCH_SUGGESTIONS,
    LOCAL_FIRST,
    HOME_FAVORITES,
    HOME_RECENT,
    HOME_ACTIONS,
    AD_BLOCK,
    COOKIE_BANNERS,
    BANNER_OVERRIDES,
    STRIP_TRACKING,
    TRACKING_PROTECTION,
    TRACKING_PROTECTION_LEVEL,
    REFERRER_POLICY,
    CUSTOM_SHIELD_RULES,
    HTTPS_ONLY,
    GLOBAL_PRIVACY_CONTROL,
    CLEAR_ON_EXIT,
    PAUSED_SITES,
    FORCE_DARK,
    FORCE_DARK_SITES,
    READER_FONT,
    READER_SIZE,
    LAYOUT,
    MENU_STYLE,
    MENU_SIDE,
    AUTO_ARCHIVE,
    SWITCHER_VIEW,
    ADDRESS_BAR,
    QUICK_SHEET,
    SWIPE_TABS,
    SHAKE_TO_REPORT,
    REPORT_DIAGNOSTICS,
    BACKGROUND_PLAY,
    AUTO_UPDATE,
    UPDATE_CHANNEL,
    PASSWORD_SERVICE,
    SPONSORBLOCK,
    NEVER_SAVE_SITES,
) + Distraction.entries.map(Distraction::key)

private fun preference(value: Any?): Preference? = when (value) {
    is String -> Preference.Text(value)
    is Boolean -> Preference.Switch(value)
    is Set<*> -> Preference.Texts(value.filterIsInstance<String>().toSet())
    else -> null
}

private fun SharedPreferences.Editor.put(key: String, preference: Preference) {
    when (preference) {
        is Preference.Text -> putString(key, preference.text)
        is Preference.Switch -> putBoolean(key, preference.on)
        is Preference.Texts -> putStringSet(key, preference.texts)
    }
}

class Settings(private val preferences: SharedPreferences) {
    private val properties = mutableListOf<Stored<*>>()

    var onboardingDone: Boolean by stored({ onboarded(preferences.all) }) { putBoolean(ONBOARDING_DONE, it) }

    init {
        keepOnboardingDecision()
    }

    var theme: ThemeMode by stored({ enumValue(THEME, ThemeMode.System) }) { putString(THEME, it.name) }

    private fun SharedPreferences.Editor.writeLayout(value: app.magpie.browser.menu.Layout) =
        putString(LAYOUT, value.encode()).remove(MENU_STYLE).remove(MENU_SIDE).remove(ADDRESS_BAR)

    private val storedLayout = stored({
        decodeLayout(preferences.getString(LAYOUT, null)) ?: legacyLayout(
            enumValue(MENU_STYLE, MenuStyle.Sheet), enumValue(MENU_SIDE, MenuSide.Right), enumValue(ADDRESS_BAR, Edge.Bottom),
        )
    }) { writeLayout(it) }

    var layout by storedLayout

    internal fun saveLayout(next: app.magpie.browser.menu.Layout): Boolean {
        val current = preferences.getString(LAYOUT, null)
        if (current != null && decodeLayout(current) == null) return false
        val editor = preferences.edit().writeLayout(next)
        if (!editor.commit()) return false
        storedLayout.reload()
        return true
    }

    var autoArchive: AutoArchive by stored({ enumValue(AUTO_ARCHIVE, AutoArchive.Never) }) { putString(AUTO_ARCHIVE, it.name) }

    var switcherView: SwitcherView by stored({ enumValue(SWITCHER_VIEW, SwitcherView.Grid) }) { putString(SWITCHER_VIEW, it.name) }

    var menuStyle: MenuStyle
        get() = layout.style
        set(value) { layout = layout.copy(style = value) }

    var menuSide: MenuSide
        get() = layout.side
        set(value) { if (value != menuSide) layout = layout.copy(bar = layout.bar.reversed()) }

    var addressBar: Edge
        get() = layout.placement.edge
        set(value) { layout = layout.copy(placement = value.placement(layout.placement.separate)) }

    var floatingBar: Boolean
        get() = layout.floatingBar
        set(value) { layout = layout.copy(floatingBar = value) }

    val menuEdge get() = layout.placement.buttons

    var search: Search by stored(::storedSearch) {
        putString(SEARCH_ENGINE, it.engine.name)
        putString(CUSTOM_SEARCH, it.custom)
    }

    var searchSuggestions: Boolean by stored({ preferences.getBoolean(SEARCH_SUGGESTIONS, true) }) {
        putBoolean(SEARCH_SUGGESTIONS, it)
    }

    var localFirst by stored({ preferences.getBoolean(LOCAL_FIRST, true) }) { putBoolean(LOCAL_FIRST, it) }

    var homeFavorites by stored({ preferences.getBoolean(HOME_FAVORITES, true) }) { putBoolean(HOME_FAVORITES, it) }

    var homeRecent by stored({ preferences.getBoolean(HOME_RECENT, false) }) { putBoolean(HOME_RECENT, it) }

    var homeActions: Set<HomeAction> by stored({
        val saved = preferences.getStringSet(HOME_ACTIONS, null).orEmpty()
        HomeAction.entries.filterTo(mutableSetOf()) { it.name in saved }
    }) { putStringSet(HOME_ACTIONS, it.map(HomeAction::name).toSet()) }

    val blankHome get() = !homeFavorites && !homeRecent

    fun useBlankHome() {
        homeFavorites = false
        homeRecent = false
    }

    var privacy: Privacy by stored(::storedPrivacy) {
        putBoolean(AD_BLOCK, it.adBlock)
        putBoolean(COOKIE_BANNERS, it.cookieBanners)
        putStringSet(BANNER_OVERRIDES, it.bannerOverrides.disk.map { (origin, hide) -> "$hide ${origin.value}" }.toSet())
        putBoolean(STRIP_TRACKING, it.stripTracking)
        putBoolean(TRACKING_PROTECTION, it.trackingProtection)
        putString(TRACKING_PROTECTION_LEVEL, it.trackingLevel.name)
        putString(REFERRER_POLICY, it.referrerPolicy.name)
        putString(CUSTOM_SHIELD_RULES, it.customRules.joinToString("\n"))
        putBoolean(HTTPS_ONLY, it.httpsOnly)
        putBoolean(GLOBAL_PRIVACY_CONTROL, it.globalPrivacyControl)
        putBoolean(CLEAR_ON_EXIT, it.clearOnExit)
        putStringSet(PAUSED_SITES, it.pausedSites.sites(Retention.Disk).map(Site::name).toSet())
    }

    var forceDark: ForceDark by stored(::storedForceDark) {
        putBoolean(FORCE_DARK, it.enabled)
        putString(FORCE_DARK_SITES, it.encodedSites())
    }

    var readerFont: ReaderFont by stored({ enumValue(READER_FONT, ReaderFont.Serif) }) { putString(READER_FONT, it.name) }

    var readerSize: ReaderSize by stored({ enumValue(READER_SIZE, ReaderSize.Medium) }) { putString(READER_SIZE, it.name) }

    var quickSheet: Boolean by stored({ preferences.getBoolean(QUICK_SHEET, false) }) { putBoolean(QUICK_SHEET, it) }

    var swipeTabs: Boolean by stored({ preferences.getBoolean(SWIPE_TABS, true) }) { putBoolean(SWIPE_TABS, it) }

    var shakeToReport: Boolean by stored({ preferences.getBoolean(SHAKE_TO_REPORT, true) }) { putBoolean(SHAKE_TO_REPORT, it) }

    var reportDiagnostics: Boolean by stored({ preferences.getBoolean(REPORT_DIAGNOSTICS, false) }) { putBoolean(REPORT_DIAGNOSTICS, it) }

    var backgroundPlay: Boolean by stored({ preferences.getBoolean(BACKGROUND_PLAY, true) }) { putBoolean(BACKGROUND_PLAY, it) }

    var autoUpdate: Boolean by stored({ preferences.getBoolean(AUTO_UPDATE, true) }) { putBoolean(AUTO_UPDATE, it) }

    var updateChannel: Channel by stored({ enumValue(UPDATE_CHANNEL, Channel.Stable) }) { putString(UPDATE_CHANNEL, it.name) }

    var passwordService: Service by stored({ enumValue(PASSWORD_SERVICE, Service.SystemAutofill) }) {
        putString(PASSWORD_SERVICE, it.name)
    }

    var neverSaveSites: Set<String> by stored({ preferences.getStringSet(NEVER_SAVE_SITES, null).orEmpty() }) {
        putStringSet(NEVER_SAVE_SITES, it)
    }

    var generator: Recipe by stored(::storedRecipe) {
        putString(GENERATOR_STYLE, it.style.name)
        putInt(GENERATOR_LENGTH, it.length)
        putStringSet(GENERATOR_CHARACTERS, it.characters.map(Characters::name).toSet())
        putInt(GENERATOR_WORDS, it.words)
        putBoolean(GENERATOR_CAPITALIZE, it.capitalize)
        putBoolean(GENERATOR_NUMBER, it.number)
    }

    var focus: Focus by stored(::storedFocus) { focus ->
        Distraction.entries.forEach { putBoolean(it.key, focus.blocks(it)) }
    }

    var sponsorBlock: SponsorBlock by stored({ SponsorBlock(preferences.getString(SPONSORBLOCK, null).orEmpty()) }) {
        putString(SPONSORBLOCK, it.config)
    }

    fun forgetPrivateChoices() {
        forceDark = forceDark.forgetPrivate()
        privacy = privacy.forgetPrivate()
    }

    fun saved(): Map<String, Preference> =
        preferences.all.filterKeys(KEYS::contains).mapNotNull { (key, value) -> preference(value)?.let { key to it } }.toMap()

    fun restore(saved: Map<String, Preference>) {
        preferences.edit {
            KEYS.forEach(::remove)
            saved.filterKeys(KEYS::contains).forEach { (key, preference) -> put(key, preference) }
        }
        properties.forEach(Stored<*>::reload)
    }

    private fun keepOnboardingDecision() {
        if (!preferences.contains(ONBOARDING_DONE)) preferences.edit { putBoolean(ONBOARDING_DONE, onboardingDone) }
    }

    private var batch: SharedPreferences.Editor? = null

    internal fun updateTogether(change: () -> Unit) {
        check(batch == null)
        preferences.edit {
            batch = this
            try {
                Snapshot.withMutableSnapshot(change)
            } finally {
                batch = null
            }
        }
    }

    private fun <T> stored(read: () -> T, write: SharedPreferences.Editor.(T) -> Unit): Stored<T> =
        Stored(read) { value ->
            val editor = batch
            if (editor == null) preferences.edit { write(value) } else editor.write(value)
        }.also { properties += it }

    private inline fun <reified T : Enum<T>> enumValue(key: String, default: T): T =
        enumValues<T>().find { it.name == preferences.getString(key, null) } ?: default

    private fun storedSearch(): Search =
        Search(enumValue(SEARCH_ENGINE, SearchEngine.DuckDuckGo), preferences.getString(CUSTOM_SEARCH, null).orEmpty())

    private fun storedForceDark(): ForceDark =
        ForceDark.stored(preferences.getBoolean(FORCE_DARK, false), preferences.getString(FORCE_DARK_SITES, null))

    private fun storedFocus(): Focus =
        Focus(Distraction.entries.filter { preferences.getBoolean(it.key, it.blockedByDefault) }.toSet())

    private fun storedRecipe(): Recipe {
        val defaults = Recipe()
        val characters = preferences.getStringSet(GENERATOR_CHARACTERS, null)?.mapNotNull { name -> Characters.entries.find { it.name == name } }
        return Recipe(
            style = enumValue(GENERATOR_STYLE, defaults.style),
            length = preferences.getInt(GENERATOR_LENGTH, defaults.length).coerceIn(LENGTHS),
            characters = characters?.toSet()?.takeIf { it.isNotEmpty() } ?: defaults.characters,
            words = preferences.getInt(GENERATOR_WORDS, defaults.words).coerceIn(WORD_COUNTS),
            capitalize = preferences.getBoolean(GENERATOR_CAPITALIZE, defaults.capitalize),
            number = preferences.getBoolean(GENERATOR_NUMBER, defaults.number),
        )
    }

    private fun storedTrackingLevel(): TrackingProtection {
        val stored = preferences.getString(TRACKING_PROTECTION_LEVEL, null)
        if (stored != null) {
            TrackingProtection.entries.find { it.name == stored }?.let { return it }
        }
        return if (preferences.getBoolean(TRACKING_PROTECTION, true)) TrackingProtection.Standard else TrackingProtection.Off
    }

    private fun storedCustomRules(): List<String> =
        preferences.getString(CUSTOM_SHIELD_RULES, null)
            .orEmpty()
            .lineSequence()
            .map(String::trim)
            .filter(String::isNotEmpty)
            .distinct()
            .toList()

    private fun storedPrivacy(): Privacy {
        val defaults = Privacy()
        val ads = preferences.getBoolean(AD_BLOCK, defaults.adBlock)
        val tracking = storedTrackingLevel()
        val overrides = preferences.getStringSet(BANNER_OVERRIDES, null).orEmpty().mapNotNull { rule ->
            val origin = Origin.of(rule.substringAfter(' ')) ?: return@mapNotNull null
            val enabled = rule.substringBefore(' ').toBooleanStrictOrNull() ?: return@mapNotNull null
            origin to enabled
        }
        return Privacy(
            adBlock = ads,
            cookieBanners = preferences.getBoolean(COOKIE_BANNERS, ShieldPreset.matching(ads, tracking)?.hidesCosmetics == true),
            bannerOverrides = Choices(overrides.toMap()),
            stripTracking = preferences.getBoolean(STRIP_TRACKING, defaults.stripTracking),
            trackingLevel = tracking,
            referrerPolicy = enumValue(REFERRER_POLICY, defaults.referrerPolicy),
            httpsOnly = preferences.getBoolean(HTTPS_ONLY, defaults.httpsOnly),
            globalPrivacyControl = preferences.getBoolean(GLOBAL_PRIVACY_CONTROL, defaults.globalPrivacyControl),
            clearOnExit = preferences.getBoolean(CLEAR_ON_EXIT, defaults.clearOnExit),
            pausedSites = Choices(preferences.getStringSet(PAUSED_SITES, null).orEmpty().associate { Site(it) to Unit }),
            customRules = storedCustomRules(),
        )
    }
}
