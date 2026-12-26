package app.magpie.browser.browser

data class ExitPlan(val closePrivateTabs: Boolean, val clearBrowsingData: Boolean, val keepNormalTabs: Boolean)

fun exitPlan(clearOnExit: Boolean): ExitPlan =
    ExitPlan(closePrivateTabs = true, clearBrowsingData = clearOnExit, keepNormalTabs = true)

fun persistedTabs(tabs: List<SavedTab>, isPrivateSpace: Boolean): List<SavedTab> =
    if (isPrivateSpace) emptyList() else tabs
