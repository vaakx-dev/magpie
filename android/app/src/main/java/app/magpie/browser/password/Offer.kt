package app.magpie.browser.password

fun worthOffering(lock: Lock, matches: List<Login>): Boolean = when (lock) {
    Lock.Locked, Lock.Challenged -> true
    Lock.Unlocked -> matches.isNotEmpty()
    Lock.SignedOut, Lock.Unavailable -> false
}
