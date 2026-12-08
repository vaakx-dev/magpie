package app.magpie.browser.browser

import android.app.Activity
import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.print.PageRange
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import android.print.PrintDocumentInfo
import android.print.PrintManager
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.io.InputStream
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private const val MAX_JOB_NAME = 64

internal fun printJobName(title: String): String {
    val clean = title.trim().replace(Regex("[\\r\\n]+"), " ")
    return (clean.ifEmpty { "Magpie page" }).take(MAX_JOB_NAME)
}

private class PdfFilePrintAdapter(
    private val file: File,
    private val documentName: String,
) : PrintDocumentAdapter() {
    override fun onLayout(
        oldAttributes: PrintAttributes?,
        newAttributes: PrintAttributes,
        cancellationSignal: CancellationSignal?,
        callback: LayoutResultCallback,
        extras: Bundle?,
    ) {
        if (cancellationSignal?.isCanceled == true) {
            callback.onLayoutCancelled()
            return
        }
        val info = PrintDocumentInfo.Builder("$documentName.pdf")
            .setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT)
            .setPageCount(PrintDocumentInfo.PAGE_COUNT_UNKNOWN)
            .build()
        callback.onLayoutFinished(info, true)
    }

    override fun onWrite(
        pages: Array<out PageRange>,
        destination: ParcelFileDescriptor,
        cancellationSignal: CancellationSignal?,
        callback: WriteResultCallback,
    ) {
        if (cancellationSignal?.isCanceled == true) {
            callback.onWriteCancelled()
            return
        }
        try {
            file.inputStream().use { input ->
                FileOutputStream(destination.fileDescriptor).use { output ->
                    input.copyTo(output)
                }
            }
            callback.onWriteFinished(arrayOf(PageRange.ALL_PAGES))
        } catch (error: IOException) {
            callback.onWriteFailed(error.message ?: "Failed to write PDF")
        }
    }

    override fun onFinish() {
        file.delete()
    }
}

private suspend fun writeTempPdf(cacheDir: File, stream: InputStream): File = withContext(Dispatchers.IO) {
    val target = File.createTempFile("magpie-print-", ".pdf", cacheDir)
    stream.use { input ->
        target.outputStream().use { output ->
            input.copyTo(output)
        }
    }
    target
}

fun printPage(activity: Activity, tab: Tab, scope: CoroutineScope, onError: (String) -> Unit) {
    val manager = activity.getSystemService(PrintManager::class.java)
    if (manager == null) {
        onError("Printing isn't available on this device")
        return
    }
    val jobName = printJobName(tab.label)
    tab.session.saveAsPdf().accept(
        { stream ->
            if (stream == null) {
                onError("Couldn't render page for printing")
                return@accept
            }
            scope.launch {
                val file = runCatching { writeTempPdf(activity.cacheDir, stream) }.getOrNull()
                if (file == null) {
                    onError("Couldn't prepare PDF")
                    return@launch
                }
                manager.print(jobName, PdfFilePrintAdapter(file, jobName), null)
            }
        },
        { onError("Couldn't render page for printing") },
    )
}
