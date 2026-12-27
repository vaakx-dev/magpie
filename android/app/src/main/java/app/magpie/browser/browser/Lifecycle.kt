package app.magpie.browser.browser

data class ExitPlan(val closePrivateTabs: Boolean, val clearBrowsingData: Boolean)

fun exitPlan(clearOnExit: Boolean): ExitPlan =
    ExitPlan(closePrivateTabs = true, clearBrowsingData = clearOnExit)

fun shouldExitOnRootBack(hasPrivateTabs: Boolean, clearOnExit: Boolean): Boolean =
    hasPrivateTabs || clearOnExit
