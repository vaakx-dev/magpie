package app.magpie.browser.browser

const val BLANK_URL = "about:blank"

fun isBlankUrl(url: String?): Boolean = url.isNullOrBlank() || url.equals(BLANK_URL, ignoreCase = true)

class TabLocation(initial: String = "") {
    var current: String = initial
        private set

    var pending: String? = null
        private set

    val blank: Boolean get() = isBlankUrl(current)

    fun restore(url: String) {
        current = url
        pending = url.takeUnless(::isBlankUrl)
    }

    fun prepareWake(): String? {
        val target = (pending ?: current).takeUnless(::isBlankUrl)
        pending = target
        if (target != null) current = target
        return target
    }

    fun startLoad(address: String) {
        current = address
        pending = address.takeUnless(::isBlankUrl)
    }

    fun onLocationChange(incoming: String?): Boolean {
        val next = incoming.orEmpty()
        if (isBlankUrl(next) && pending != null) return false
        current = next
        pending = null
        return true
    }

    fun reloadTarget(): String? = pending?.takeUnless(::isBlankUrl)
}
