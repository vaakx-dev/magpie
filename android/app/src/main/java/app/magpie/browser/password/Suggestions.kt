package app.magpie.browser.password

sealed interface Suggestions {
    data object Hidden : Suggestions

    data object Unlock : Suggestions

    data class Logins(val logins: List<Login>) : Suggestions
}

fun suggestions(lock: Lock, matches: List<Login>): Suggestions = when (lock) {
    Lock.Locked, Lock.Challenged -> Suggestions.Unlock
    Lock.Unlocked -> Suggestions.Logins(matches)
    Lock.SignedOut, Lock.Unavailable -> Suggestions.Hidden
}
