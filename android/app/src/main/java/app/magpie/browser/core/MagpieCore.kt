package app.magpie.browser.core

object MagpieCore {
    val loaded: Boolean = try {
        System.loadLibrary("magpie_core")
        true
    } catch (missing: UnsatisfiedLinkError) {
        false
    }

    external fun cleanUrl(url: String, stripTracking: Boolean): String?

    external fun focusScript(blocked: String): String?

    external fun focusUpdate(blocked: String): String?

    external fun focusRedirect(blocked: String, url: String): String?

    external fun sponsorBlockScript(): String?

    external fun sponsorBlockView(config: String): String?

    external fun sponsorBlockSwitch(config: String, key: String, on: Boolean): String?

    external fun sponsorBlockResume(config: String, channel: String): String?

    external fun sponsorBlockAnswer(config: String, request: String): String?

    external fun cachedFilters(dataDir: String): ByteArray?

    external fun refreshedFilters(dataDir: String): ByteArray?

    external fun blocksPopup(target: String, opener: String): Boolean

    external fun init(dataDir: String)

    external fun bitwardenStatus(): String?

    external fun bitwardenSignIn(server: String, email: String, password: String): String?

    external fun bitwardenAnswer(method: String, code: String): String?

    external fun bitwardenSendEmailCode(): String?

    external fun bitwardenUnlock(password: String): String?

    external fun bitwardenLock(): String?

    external fun bitwardenSignOut(): String?

    external fun bitwardenKey(): ByteArray?

    external fun bitwardenUnlockWithKey(key: ByteArray): String?

    external fun bitwardenMatches(url: String): String?

    external fun bitwardenSearch(query: String): String?

    external fun bitwardenSync(): String?

    external fun bitwardenCreateLogin(name: String, username: String, password: String, uri: String): String?

    external fun bitwardenChangePassword(id: String, password: String): String?

    external fun bitwardenTotp(secret: String): String?

    external fun updateDue(dataDir: String): Boolean

    external fun updateCheck(dataDir: String, version: String, abis: String, channel: String): String?

    external fun filtersRefreshWithCustom(dataDir: String, customJson: String): ByteArray?

    external fun filtersRebuildWithCustom(dataDir: String, customJson: String): ByteArray?

    external fun bitwardenDeleteLogin(id: String, permanent: Boolean): String?

    external fun importCsvPasswords(csv: String): String?

    external fun importBookmarksHtml(html: String): String?

    external fun exportBookmarksHtml(itemsJson: String): String?

    external fun backupParse(json: String): String?

    external fun backupSerialize(backupJson: String): String?
}
