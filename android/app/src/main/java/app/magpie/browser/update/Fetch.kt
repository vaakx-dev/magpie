package app.magpie.browser.update

import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.HttpURLConnection
import java.net.URI
import java.net.URISyntaxException
import java.security.MessageDigest

private const val CONNECT_TIMEOUT_MS = 15_000
private const val READ_TIMEOUT_MS = 30_000
private const val BUFFER_BYTES = 64 * 1024
private const val WHOLE_PERCENT = 100
private const val PARTIAL_SUFFIX = ".part"
private const val MAX_REDIRECTS = 5
private const val OFFICIAL_SCHEME = "https"
private const val NO_PORT = -1
private const val LOCATION = "Location"
private const val UNTRUSTED = "The update isn't hosted on Magpie's GitHub releases, so it wasn't downloaded"
private const val UNVERIFIED = "The release has no checksum for this download, so it wasn't installed"
private const val MISMATCH = "The download didn't match its checksum, so it wasn't installed"
private const val LOST = "GitHub redirected the download too many times"
private val OFFICIAL_HOSTS = setOf("github.com", "objects.githubusercontent.com", "release-assets.githubusercontent.com")
private val SUCCESS = 200..299
private val REDIRECTS = 300..399

private fun percent(received: Long, size: Long): Int =
    if (size <= 0) WHOLE_PERCENT else (received * WHOLE_PERCENT / size).toInt().coerceAtMost(WHOLE_PERCENT)

private fun copy(input: InputStream, output: OutputStream, digest: MessageDigest, size: Long, onProgress: (Int) -> Unit) {
    val buffer = ByteArray(BUFFER_BYTES)
    var received = 0L
    var reported = -1
    while (true) {
        val read = input.read(buffer)
        if (read < 0) return
        digest.update(buffer, 0, read)
        output.write(buffer, 0, read)
        received += read
        val done = percent(received, size)
        if (done != reported) {
            reported = done
            onProgress(done)
        }
    }
}

private fun official(address: URI): Boolean =
    address.scheme?.lowercase() == OFFICIAL_SCHEME &&
        address.host?.lowercase() in OFFICIAL_HOSTS &&
        address.port == NO_PORT &&
        address.rawUserInfo == null

private fun trusted(address: URI): URI = address.takeIf(::official) ?: throw IOException(UNTRUSTED)

private fun trusted(address: String): URI = try {
    trusted(URI(address))
} catch (malformed: URISyntaxException) {
    throw IOException(UNTRUSTED)
}

internal fun redirected(from: URI, location: String?): URI {
    val next = location ?: throw IOException("GitHub redirected the download without saying where")
    return try {
        trusted(from.resolve(next))
    } catch (malformed: IllegalArgumentException) {
        throw IOException(UNTRUSTED)
    }
}

private fun connect(address: URI): HttpURLConnection {
    val connection = address.toURL().openConnection() as HttpURLConnection
    connection.instanceFollowRedirects = false
    connection.connectTimeout = CONNECT_TIMEOUT_MS
    connection.readTimeout = READ_TIMEOUT_MS
    return connection
}

private fun open(address: URI): HttpURLConnection {
    var current = address
    repeat(MAX_REDIRECTS + 1) {
        val connection = connect(current)
        val status = connection.responseCode
        if (status in SUCCESS) return connection
        val location = connection.getHeaderField(LOCATION)
        connection.disconnect()
        if (status !in REDIRECTS) throw IOException("GitHub answered with error $status")
        current = redirected(current, location)
    }
    throw IOException(LOST)
}

private fun hex(bytes: ByteArray): String = bytes.joinToString("") { "%02x".format(it) }

private fun save(address: URI, download: Download, file: File, onProgress: (Int) -> Unit): String {
    val digest = MessageDigest.getInstance("SHA-256")
    val connection = open(address)
    try {
        connection.inputStream.use { input -> file.outputStream().use { output -> copy(input, output, digest, download.size, onProgress) } }
    } finally {
        connection.disconnect()
    }
    return hex(digest.digest())
}

fun fetch(download: Download, folder: File, onProgress: (Int) -> Unit): File {
    val expected = download.sha256 ?: throw IOException(UNVERIFIED)
    if (File(download.name).name != download.name) throw IOException("The update has an unsafe file name")
    val address = trusted(download.url)
    folder.deleteRecursively()
    if (!folder.mkdirs()) throw IOException("Couldn't make room for the update")
    val partial = File(folder, download.name + PARTIAL_SUFFIX)
    val digest = save(address, download, partial, onProgress)
    if (!expected.equals(digest, ignoreCase = true)) {
        partial.delete()
        throw IOException(MISMATCH)
    }
    val target = File(folder, download.name)
    if (!partial.renameTo(target)) throw IOException("Couldn't save the update")
    return target
}
