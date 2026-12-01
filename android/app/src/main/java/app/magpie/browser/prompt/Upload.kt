package app.magpie.browser.prompt

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.io.FileNotFoundException
import java.util.UUID

private const val UPLOADS = "uploads"
private const val UNNAMED = "upload"
private val SEPARATORS = Regex("""[\\/]""")

private fun displayName(context: Context, uri: Uri): String? =
    context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
        if (cursor.moveToFirst()) cursor.getString(0) else null
    }

private fun safeName(name: String?): String =
    name?.replace(SEPARATORS, "_")?.takeIf { it.trim('.', ' ').isNotEmpty() } ?: UNNAMED

private fun copy(context: Context, uri: Uri, folder: File): Uri {
    val file = File(folder, safeName(displayName(context, uri)))
    val input = context.contentResolver.openInputStream(uri) ?: throw FileNotFoundException(uri.toString())
    input.use { source -> file.outputStream().use { source.copyTo(it) } }
    return Uri.fromFile(file)
}

class Uploads(private val context: Context, scope: CoroutineScope) {
    private val root = File(context.cacheDir, UPLOADS)
    private val leftovers = scope.launch(Dispatchers.IO) { root.deleteRecursively() }

    private fun folder(tab: Long): File = File(root, tab.toString())

    suspend fun copy(tab: Long, picked: List<Uri>): List<Uri> {
        leftovers.join()
        return withContext(Dispatchers.IO) {
            val batch = File(folder(tab), UUID.randomUUID().toString()).apply { mkdirs() }
            val copied = runCatching { picked.map { copy(context, it, batch) } }
            if (copied.isFailure) batch.deleteRecursively()
            copied.getOrThrow()
        }
    }

    suspend fun clear(tab: Long) {
        leftovers.join()
        withContext(Dispatchers.IO) { folder(tab).deleteRecursively() }
    }
}
