package app.magpie.browser.download

import android.content.ActivityNotFoundException
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.text.format.Formatter
import android.webkit.MimeTypeMap
import androidx.annotation.RequiresApi
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.FileProvider
import app.magpie.browser.storage.JsonFile
import app.magpie.browser.storage.Retention
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.atomic.AtomicInteger
import kotlin.coroutines.coroutineContext
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.mozilla.geckoview.WebResponse

enum class Progress { Running, Paused, Done, Failed, Cancelled }

private val NEXT_ID = AtomicInteger(1)
private val HTTP_SCHEME = Regex("^https?://", RegexOption.IGNORE_CASE)
private val CONTENT_RANGE_TOTAL = Regex("^bytes\\s+\\d+-\\d+/(\\d+)$", RegexOption.IGNORE_CASE)

internal fun resumableUrl(uri: String?): String? = uri?.trim()?.takeIf { HTTP_SCHEME.containsMatchIn(it) }

internal fun rangeHeader(offset: Long): String? = offset.takeIf { it > 0L }?.let { "bytes=$it-" }

internal fun parseContentRangeTotal(header: String?): Long? =
    header?.trim()?.let { CONTENT_RANGE_TOTAL.matchEntire(it)?.groupValues?.get(1)?.toLongOrNull() }

class Download(
    val name: String,
    val type: String,
    total: Long?,
    val retention: Retention,
    val url: String? = null,
) {
    var total by mutableStateOf(total)
    var progress by mutableStateOf(Progress.Running)
    var received by mutableLongStateOf(0L)
    var uri by mutableStateOf<Uri?>(null)
    internal var job: Job? = null
    internal var staging: File? = null
    internal var pausing = false
    internal val notificationId: Int = NEXT_ID.getAndIncrement()

    val fraction: Float? get() = total?.takeIf { it > 0 }?.let { (received.toFloat() / it).coerceAtMost(1f) }

    val canPause: Boolean get() = progress == Progress.Running && url != null

    val canResume: Boolean get() = progress == Progress.Paused && url != null

    val canRetry: Boolean get() = (progress == Progress.Failed || progress == Progress.Cancelled) && url != null

    fun cancel() {
        pausing = false
        job?.cancel()
    }
}

private class Target(val uri: Uri, val output: OutputStream, val discard: () -> Unit, val publish: () -> Unit = {})

private const val FALLBACK_TYPE = "application/octet-stream"
private const val DOWNLOADS_FILE = "downloads.json"
private const val STAGING_DIR = "downloads"
private const val CONNECT_TIMEOUT_MS = 15_000
private const val READ_TIMEOUT_MS = 30_000
private val PROGRESS_LABELS = mapOf(
    Progress.Done to "Saved to Downloads",
    Progress.Failed to "Download failed",
    Progress.Cancelled to "Cancelled",
)

fun contentUri(context: Context, file: File): Uri = FileProvider.getUriForFile(context, "${context.packageName}.files", file)

fun Download.detail(context: Context): String {
    PROGRESS_LABELS[progress]?.let { return it }
    val done = Formatter.formatShortFileSize(context, received)
    val sized = total?.let { "$done of ${Formatter.formatShortFileSize(context, it)}" } ?: done
    return if (progress == Progress.Paused) "Paused · $sized" else sized
}

fun Download.open(context: Context) {
    val intent = Intent(Intent.ACTION_VIEW).setDataAndType(uri, type).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    try {
        context.startActivity(intent)
    } catch (missing: ActivityNotFoundException) {
        context.startActivity(Intent.createChooser(intent, name))
    }
}

fun Download.share(context: Context) {
    val target = uri ?: return
    val intent = Intent(Intent.ACTION_SEND)
        .setType(type)
        .putExtra(Intent.EXTRA_STREAM, target)
        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    runCatching { context.startActivity(Intent.createChooser(intent, name)) }
}

private fun mediaType(response: WebResponse): String =
    response.headers["Content-Type"]?.substringBefore(';')?.trim()?.ifEmpty { null } ?: FALLBACK_TYPE

private fun describe(response: WebResponse, retention: Retention): Download {
    val type = mediaType(response)
    val extension = MimeTypeMap.getSingleton().getExtensionFromMimeType(type)
    val name = fileName(response.headers["Content-Disposition"], response.uri, extension)
    return Download(name, type, response.headers["Content-Length"]?.toLongOrNull(), retention, resumableUrl(response.uri))
}

class Downloads(private val context: Context, private val scope: CoroutineScope) {
    private val ledger = Ledger(JsonFile(context, DOWNLOADS_FILE, scope))
    private val notifications = DownloadNotifications(context)
    val list: List<Download> get() = ledger.list
    var announced by mutableStateOf<Download?>(null)
        private set

    fun save(response: WebResponse, retention: Retention) {
        val download = describe(response, retention)
        ledger.add(download)
        announced = download
        when (val body = response.body) {
            null -> {
                ledger.finish(download, Progress.Failed)
                notifications.update(download, force = true)
            }
            else -> {
                notifications.update(download, force = true)
                download.job = scope.launch { receiveStream(download, body) }
            }
        }
    }

    fun pause(download: Download) {
        if (!download.canPause) return
        download.pausing = true
        download.job?.cancel()
    }

    fun cancel(download: Download) {
        download.pausing = false
        download.job?.cancel()
        download.staging?.delete()
        download.staging = null
        ledger.finish(download, Progress.Cancelled)
        notifications.cancel(download)
    }

    fun resume(download: Download) {
        if (!download.canResume) return
        startRemote(download, resumeExisting = true)
    }

    fun retry(download: Download) {
        if (!download.canRetry) return
        download.staging?.delete()
        download.staging = null
        download.received = 0L
        startRemote(download, resumeExisting = false)
    }

    fun dismiss(download: Download) {
        if (announced == download) announced = null
    }

    fun remove(download: Download) {
        download.pausing = false
        download.job?.cancel()
        download.staging?.delete()
        download.staging = null
        notifications.cancel(download)
        ledger.remove(download)
        if (announced == download) announced = null
    }

    fun delete(download: Download) {
        download.uri?.let { uri -> runCatching { context.contentResolver.delete(uri, null, null) } }
        remove(download)
    }

    fun clearCompleted() {
        list.filter { it.progress == Progress.Done }.forEach(notifications::cancel)
        ledger.clearCompleted()
        if (announced !in list) announced = null
    }

    fun clear() {
        list.filter { it.progress != Progress.Running }.forEach {
            it.staging?.delete()
            it.staging = null
            notifications.cancel(it)
        }
        ledger.clear()
        if (announced !in list) announced = null
    }

    fun flush() {
        ledger.flush()
    }

    private fun startRemote(download: Download, resumeExisting: Boolean) {
        val url = download.url ?: return
        download.pausing = false
        download.progress = Progress.Running
        announced = download
        notifications.update(download, force = true)
        download.job = scope.launch { receiveRemote(download, url, resumeExisting) }
    }

    private fun stagingFile(download: Download): File {
        download.staging?.let { return it }
        val dir = File(context.cacheDir, STAGING_DIR).apply { mkdirs() }
        return File(dir, "part-${download.notificationId}-${System.currentTimeMillis()}.part").also {
            download.staging = it
        }
    }

    private suspend fun receiveStream(download: Download, body: InputStream) {
        val part = stagingFile(download)
        try {
            download.uri = withContext(Dispatchers.IO) {
                body.use { input ->
                    FileOutputStream(part, false).use { output -> copy(download, input, output) }
                }
                publishStaging(download, part)
            }
            part.delete()
            download.staging = null
            ledger.finish(download, Progress.Done)
            notifications.update(download, force = true)
        } catch (cancelled: CancellationException) {
            handleCancellation(download, part)
            throw cancelled
        } catch (failure: Exception) {
            ledger.finish(download, Progress.Failed)
            notifications.update(download, force = true)
        }
    }

    private suspend fun receiveRemote(download: Download, url: String, resumeExisting: Boolean) {
        val part = stagingFile(download)
        try {
            download.uri = withContext(Dispatchers.IO) {
                val existingBytes = if (resumeExisting && part.isFile) part.length() else 0L
                val connection = (URL(url).openConnection() as HttpURLConnection).apply {
                    connectTimeout = CONNECT_TIMEOUT_MS
                    readTimeout = READ_TIMEOUT_MS
                    instanceFollowRedirects = true
                    rangeHeader(existingBytes)?.let { setRequestProperty("Range", it) }
                }
                try {
                    connection.connect()
                    val code = connection.responseCode
                    if (code !in 200..299) throw IOException("HTTP $code")
                    val append = code == HttpURLConnection.HTTP_PARTIAL && existingBytes > 0L
                    if (append) {
                        download.received = existingBytes
                        parseContentRangeTotal(connection.getHeaderField("Content-Range"))?.let { download.total = it }
                    } else {
                        download.received = 0L
                        connection.contentLengthLong.takeIf { it > 0L }?.let { download.total = it }
                    }
                    connection.inputStream.use { input ->
                        FileOutputStream(part, append).use { output -> copy(download, input, output) }
                    }
                } finally {
                    connection.disconnect()
                }
                publishStaging(download, part)
            }
            part.delete()
            download.staging = null
            ledger.finish(download, Progress.Done)
            notifications.update(download, force = true)
        } catch (cancelled: CancellationException) {
            handleCancellation(download, part)
            throw cancelled
        } catch (failure: Exception) {
            ledger.finish(download, Progress.Failed)
            notifications.update(download, force = true)
        }
    }

    private fun handleCancellation(download: Download, part: File) {
        if (download.pausing) {
            download.pausing = false
            ledger.finish(download, Progress.Paused)
            notifications.update(download, force = true)
        } else {
            part.delete()
            download.staging = null
            ledger.finish(download, Progress.Cancelled)
            notifications.cancel(download)
        }
    }

    private suspend fun copy(download: Download, body: InputStream, output: OutputStream) {
        val buffer = ByteArray(DEFAULT_BUFFER_SIZE)
        while (true) {
            coroutineContext.ensureActive()
            val read = body.read(buffer)
            if (read < 0) return
            output.write(buffer, 0, read)
            download.received += read
            notifications.update(download)
        }
    }

    private fun publishStaging(download: Download, part: File): Uri {
        val target = target(download)
        try {
            part.inputStream().use { input ->
                target.output.use { output -> input.copyTo(output) }
            }
            target.publish()
            return target.uri
        } catch (failure: Exception) {
            target.discard()
            throw failure
        }
    }

    private fun target(download: Download): Target =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) sharedTarget(download) else privateTarget(download)

    @RequiresApi(Build.VERSION_CODES.Q)
    private fun sharedTarget(download: Download): Target {
        val resolver = context.contentResolver
        val details = ContentValues().apply {
            put(MediaStore.Downloads.DISPLAY_NAME, download.name)
            put(MediaStore.Downloads.MIME_TYPE, download.type)
            put(MediaStore.Downloads.IS_PENDING, 1)
        }
        val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, details) ?: throw IOException("No download folder")
        val discard = { resolver.delete(uri, null, null); Unit }
        val output = resolver.openOutputStream(uri)
        if (output == null) {
            discard()
            throw IOException("Can't write ${download.name}")
        }
        val publish = { resolver.update(uri, ContentValues().apply { put(MediaStore.Downloads.IS_PENDING, 0) }, null, null); Unit }
        return Target(uri, output, discard, publish)
    }

    private fun privateTarget(download: Download): Target {
        val folder = context.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS) ?: throw IOException("No download folder")
        val file = File(folder, download.name)
        return Target(contentUri(context, file), file.outputStream(), discard = { file.delete() })
    }
}
