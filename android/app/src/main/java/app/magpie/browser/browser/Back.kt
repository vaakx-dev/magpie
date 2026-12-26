package app.magpie.browser.browser

sealed interface TabOrigin {
    data object User : TabOrigin
    data class Opener(val tabId: Long) : TabOrigin
    data object External : TabOrigin
}

sealed interface BackAction {
    data object GoBack : BackAction
    data class CloseToOpener(val openerTabId: Long) : BackAction
    data object CloseAndLeaveApp : BackAction
    data object PassThrough : BackAction
}

fun backAction(canGoBack: Boolean, origin: TabOrigin): BackAction = when {
    canGoBack -> BackAction.GoBack
    origin is TabOrigin.Opener -> BackAction.CloseToOpener(origin.tabId)
    origin is TabOrigin.External -> BackAction.CloseAndLeaveApp
    else -> BackAction.PassThrough
}
