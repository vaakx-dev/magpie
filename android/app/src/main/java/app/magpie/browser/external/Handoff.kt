package app.magpie.browser.external

enum class Handoff { Open, Confirm }

data class Navigation(val userGesture: Boolean, val typed: Boolean)

data class PendingAppLink(val uri: String, val app: ExternalApp)

sealed interface HandoffAction {
    data class Open(val uri: String, val packageName: String?) : HandoffAction
    data class Confirm(val link: PendingAppLink) : HandoffAction
    data class Fallback(val url: String) : HandoffAction
    data object Unavailable : HandoffAction
    data object Ignore : HandoffAction
}

fun handoff(navigation: Navigation): Handoff =
    if (navigation.userGesture || navigation.typed) Handoff.Open else Handoff.Confirm

fun decideHandoff(
    uri: String,
    navigation: Navigation,
    handler: ExternalApp?,
    shown: Boolean,
): HandoffAction {
    if (handler == null) {
        val web = fallback(uri)
        if (web != null) return HandoffAction.Fallback(web)
        return if (handoff(navigation) == Handoff.Open) HandoffAction.Unavailable else HandoffAction.Ignore
    }
    return when (handoff(navigation)) {
        Handoff.Open -> HandoffAction.Open(uri, handler.packageName)
        Handoff.Confirm -> if (shown) HandoffAction.Confirm(PendingAppLink(uri, handler)) else HandoffAction.Ignore
    }
}
