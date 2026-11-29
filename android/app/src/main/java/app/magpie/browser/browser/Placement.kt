package app.magpie.browser.browser

fun <T> MutableList<T>.insertAfter(anchor: T?, item: T) {
    val index = indexOf(anchor)
    if (index < 0) add(item) else add(index + 1, item)
}
