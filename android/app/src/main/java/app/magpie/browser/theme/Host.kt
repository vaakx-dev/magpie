package app.magpie.browser.theme

import java.net.URI

private val SCHEME_PREFIX = Regex("^[a-z][a-z0-9+.-]*://", RegexOption.IGNORE_CASE)
private val WWW_PREFIX = Regex("^www\\.", RegexOption.IGNORE_CASE)

fun host(url: String): String =
    runCatching { URI(url).host }.getOrNull()?.removePrefix("www.") ?: url.replace(SCHEME_PREFIX, "")

fun bare(url: String): String = url.replace(SCHEME_PREFIX, "").replace(WWW_PREFIX, "").removeSuffix("/")
