package app.magpie.browser.settings

import android.content.Intent
import androidx.core.content.FileProvider
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.CreateDocument
import androidx.activity.result.contract.ActivityResultContracts.OpenDocument
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Restore
import androidx.compose.material.icons.outlined.Save
import androidx.compose.material.icons.outlined.Share
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import app.magpie.browser.backup.BACKUP_TYPE
import app.magpie.browser.backup.BACKUP_TYPES
import app.magpie.browser.blueprint.Customization
import app.magpie.browser.blueprint.decode
import app.magpie.browser.blueprint.encode
import app.magpie.browser.theme.Confirmation
import app.magpie.browser.theme.Note
import app.magpie.browser.theme.Section
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private const val FILE_NAME = "Layout.magpie-blueprint.json"

private suspend fun <T> document(action: () -> T): T? = withContext(Dispatchers.IO) {
    try {
        action()
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (_: Exception) {
        null
    }
}

@Composable
internal fun Blueprints(settings: Settings) {
    val context = LocalContext.current
    val resolver = context.contentResolver
    val scope = rememberCoroutineScope()
    var message by remember { mutableStateOf<String?>(null) }
    var preview by remember { mutableStateOf<Customization?>(null) }
    var undo by remember { mutableStateOf<Customization?>(null) }
    val exporter = rememberLauncherForActivityResult(CreateDocument(BACKUP_TYPE)) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        val current = Customization(settings)
        scope.launch {
            val saved = document {
                val json = current.encode()
                requireNotNull(resolver.openOutputStream(uri, "wt")).bufferedWriter().use { it.write(json) }
                uri
            }
            message = if (saved == null) "Couldn't save the Blueprint. Choose another location." else "Blueprint saved"
        }
    }
    val importer = rememberLauncherForActivityResult(OpenDocument()) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        val current = Customization(settings)
        scope.launch {
            val next = document { requireNotNull(resolver.openInputStream(uri)).use { decode(it, current) } }
            message = when (next) {
                null -> "Couldn't read this Blueprint. Choose a valid Magpie Blueprint file."
                current -> "No settings would change."
                else -> null
            }
            preview = next?.takeUnless { it == current }
        }
    }
    Section("Magpie Blueprints")
    Card(buildList<Line> {
        add { Item(Icons.Outlined.Save, "Export Blueprint", { exporter.launch(FILE_NAME) }, "Layout and defaults only, no browsing data") }
        add {
            Item(Icons.Outlined.Share, "Share Blueprint", {
                val current = Customization(settings)
                scope.launch {
                    val uri = document {
                        val folder = File(context.cacheDir, "blueprints").apply { mkdirs() }
                        val file = File(folder, FILE_NAME).apply { writeText(current.encode()) }
                        FileProvider.getUriForFile(context, "${context.packageName}.files", file)
                    }
                    if (uri == null) {
                        message = "Couldn't share the Blueprint. Try exporting it instead."
                        return@launch
                    }
                    val send = Intent(Intent.ACTION_SEND).setType(BACKUP_TYPE)
                        .putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    context.startActivity(Intent.createChooser(send, null))
                }
            })
        }
        add { Item(Icons.Outlined.Restore, "Import Blueprint", { importer.launch(BACKUP_TYPES) }, "Review changes before applying") }
        undo?.let { previous ->
            add {
                Item(Icons.Outlined.Restore, "Undo import", {
                    previous.applyTo(settings)
                    message = "Previous settings restored"
                    undo = null
                })
            }
        }
    })
    message?.let { Note(it) }
    preview?.let { next ->
        val current = Customization(settings)
        Confirmation(
            "Apply Blueprint?", next.changes(current), "Apply",
            onConfirm = {
                undo = current
                next.applyTo(settings)
                preview = null
                message = "Blueprint applied"
            },
            onDismiss = { preview = null },
        )
    }
}
