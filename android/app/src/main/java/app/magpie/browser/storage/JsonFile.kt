package app.magpie.browser.storage

import android.content.Context
import androidx.core.util.AtomicFile
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.consumeEach
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONException
import org.json.JSONObject
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.nio.file.Files
import java.nio.file.StandardCopyOption.ATOMIC_MOVE
import java.nio.file.StandardCopyOption.REPLACE_EXISTING
import java.util.concurrent.atomic.AtomicReference

private const val CORRUPT_SUFFIX = ".corrupt"
private const val SAVE_DELAY_MS = 500L

class JsonFile(private val path: File, scope: CoroutineScope) {
    constructor(context: Context, name: String, scope: CoroutineScope) : this(File(context.filesDir, name), scope)

    private val file = AtomicFile(path)
    private val pending = AtomicReference<(() -> JSONObject)?>(null)
    private val requests = Channel<Unit>(Channel.CONFLATED)

    init {
        scope.launch(Dispatchers.IO) {
            requests.consumeEach {
                delay(SAVE_DELAY_MS)
                flush()
            }
        }
    }

    fun <T> read(decode: (JSONObject) -> T): T? {
        val text = try {
            file.readFully().decodeToString()
        } catch (missing: FileNotFoundException) {
            return null
        } catch (unreadable: IOException) {
            setAside()
            return null
        }
        return try {
            decode(JSONObject(text))
        } catch (corrupt: JSONException) {
            setAside()
            null
        }
    }

    fun write(encode: () -> JSONObject) {
        pending.set(encode)
        requests.trySend(Unit)
    }

    fun flush(): Boolean = synchronized(file) {
        val encode = pending.getAndSet(null) ?: return true
        val saved = save(encode().toString())
        if (!saved) pending.compareAndSet(null, encode)
        saved
    }

    private fun save(text: String): Boolean {
        val next = File(path.parentFile, "${path.name}.new")
        return try {
            next.outputStream().use { stream ->
                stream.write(text.encodeToByteArray())
                stream.fd.sync()
            }
            Files.move(next.toPath(), path.toPath(), ATOMIC_MOVE, REPLACE_EXISTING)
            true
        } catch (failed: IOException) {
            next.delete()
            false
        }
    }

    private fun setAside() {
        val copy = File(path.path + CORRUPT_SUFFIX)
        copy.delete()
        path.renameTo(copy)
    }
}
