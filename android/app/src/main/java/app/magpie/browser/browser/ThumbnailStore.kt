package app.magpie.browser.browser

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException

private const val THUMBNAILS_DIR = "thumbnails"
private const val THUMBNAIL_EXT = ".jpg"
private const val TEMP_EXT = ".tmp"
private const val JPEG_QUALITY = 80
private val VALID_KEY = Regex("[A-Za-z0-9_-]{1,128}")

class ThumbnailStore(private val dir: File) {
    constructor(context: Context) : this(File(context.filesDir, THUMBNAILS_DIR))

    fun save(key: String, bitmap: Bitmap): Boolean {
        val output = ByteArrayOutputStream()
        if (!bitmap.compress(Bitmap.CompressFormat.JPEG, JPEG_QUALITY, output)) return false
        return saveBytes(key, output.toByteArray())
    }

    fun load(key: String): ImageBitmap? {
        val bytes = loadBytes(key) ?: return null
        return BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.asImageBitmap()
    }

    fun saveBytes(key: String, bytes: ByteArray): Boolean {
        val target = fileFor(key) ?: return false
        if (!dir.exists() && !dir.mkdirs()) return false
        val temp = File(dir, "$key$TEMP_EXT")
        return try {
            temp.writeBytes(bytes)
            if (target.exists()) target.delete()
            if (temp.renameTo(target)) {
                true
            } else {
                temp.delete()
                false
            }
        } catch (_: IOException) {
            temp.delete()
            false
        }
    }

    fun loadBytes(key: String): ByteArray? {
        val target = fileFor(key) ?: return null
        if (!target.isFile) return null
        return try {
            target.readBytes()
        } catch (_: IOException) {
            null
        }
    }

    fun delete(key: String) {
        fileFor(key)?.delete()
    }

    fun prune(keep: Set<String>) {
        val files = dir.listFiles() ?: return
        for (file in files) {
            val name = file.name
            if (name.endsWith(TEMP_EXT)) {
                file.delete()
                continue
            }
            if (!name.endsWith(THUMBNAIL_EXT)) continue
            val key = name.removeSuffix(THUMBNAIL_EXT)
            if (key !in keep) file.delete()
        }
    }

    fun clear() {
        dir.listFiles()?.forEach(File::delete)
    }

    private fun fileFor(key: String): File? =
        if (VALID_KEY.matches(key)) File(dir, "$key$THUMBNAIL_EXT") else null
}
