package app.magpie.browser.browser

fun <T> MutableList<T>.insertAfter(anchor: T?, item: T) {
    val index = indexOf(anchor)
    if (index < 0) add(item) else add(index + 1, item)
}

fun <T> successor(siblings: List<T>, lost: T, remaining: Set<T>): T? {
    val index = siblings.indexOf(lost)
    if (index < 0) return siblings.firstOrNull { it in remaining }
    val before = siblings.take(index).lastOrNull { it in remaining }
    return before ?: siblings.drop(index + 1).firstOrNull { it in remaining }
}
