package app.magpie.browser.report

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.os.Build
import androidx.core.content.FileProvider
import app.magpie.browser.BuildConfig
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileOutputStream
import java.time.Instant
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

private const val REPORTS_DIR = "reports"
private const val REPORT_PREFIX = "magpie-report-"
private const val REPORT_SUFFIX = ".zip"
private const val SCREENSHOT_ENTRY = "screenshot.png"
private const val REPORT_TEXT_ENTRY = "report.txt"
private const val ZIP_MIME = "application/zip"
private val FILE_TIMESTAMP = DateTimeFormatter.ofPattern("yyyyMMdd-HHmmss").withZone(ZoneOffset.UTC)

data class Diagnostics(
    val appVersion: String,
    val buildSha: String,
    val androidVersion: String,
    val apiLevel: Int,
    val deviceModel: String,
    val screenResolution: String,
) {
    val versionSummary: String
        get() = if (buildSha.isBlank()) appVersion else "$appVersion ($buildSha)"

    fun chips(): List<String> = listOf(
        "Magpie $versionSummary",
        "Android $androidVersion (API $apiLevel)",
        deviceModel,
        screenResolution,
    )
}

fun collectDiagnostics(context: Context): Diagnostics {
    val display = context.resources.displayMetrics
    val manufacturer = Build.MANUFACTURER.orEmpty().trim()
    val model = Build.MODEL.orEmpty().trim()
    val device = if (model.startsWith(manufacturer, ignoreCase = true)) model else "$manufacturer $model".trim()
    return Diagnostics(
        appVersion = "${BuildConfig.VERSION_NAME} (${BuildConfig.VERSION_CODE})",
        buildSha = BuildConfig.BUILD_SHA,
        androidVersion = Build.VERSION.RELEASE.orEmpty(),
        apiLevel = Build.VERSION.SDK_INT,
        deviceModel = device,
        screenResolution = "${display.widthPixels}x${display.heightPixels}",
    )
}

fun formatReportText(note: String, timestampIso: String, diagnostics: Diagnostics?): String = buildString {
    appendLine("Magpie Problem Report")
    appendLine("Timestamp: $timestampIso")
    appendLine()
    appendLine("Note:")
    appendLine(note.trim().ifEmpty { "(No description provided)" })
    if (diagnostics != null) {
        appendLine()
        appendLine("Diagnostics:")
        appendLine("App: ${diagnostics.versionSummary}")
        appendLine("Android: ${diagnostics.androidVersion} (API ${diagnostics.apiLevel})")
        appendLine("Device: ${diagnostics.deviceModel}")
        appendLine("Screen: ${diagnostics.screenResolution}")
    }
}

private fun cleanOldReports(reportsDir: File) {
    reportsDir.listFiles()
        ?.filter { it.isFile && it.name.startsWith(REPORT_PREFIX) && it.name.endsWith(REPORT_SUFFIX) }
        ?.forEach(File::delete)
}

fun writeReportZip(
    reportsDir: File,
    timestampLabel: String,
    reportText: String,
    screenshotPng: ByteArray?,
): File {
    reportsDir.mkdirs()
    cleanOldReports(reportsDir)
    val file = File(reportsDir, "$REPORT_PREFIX$timestampLabel$REPORT_SUFFIX")
    ZipOutputStream(FileOutputStream(file)).use { zip ->
        zip.putNextEntry(ZipEntry(REPORT_TEXT_ENTRY))
        zip.write(reportText.toByteArray(Charsets.UTF_8))
        zip.closeEntry()
        if (screenshotPng != null) {
            zip.putNextEntry(ZipEntry(SCREENSHOT_ENTRY))
            zip.write(screenshotPng)
            zip.closeEntry()
        }
    }
    return file
}

fun buildReportZip(
    context: Context,
    screenshot: Bitmap?,
    marks: List<Mark>,
    note: String,
    diagnostics: Diagnostics?,
    now: Instant = Instant.now(),
): File {
    val png = screenshot?.let { source ->
        val annotated = compositeBitmap(source, marks)
        try {
            ByteArrayOutputStream().use { out ->
                annotated.compress(Bitmap.CompressFormat.PNG, 100, out)
                out.toByteArray()
            }
        } finally {
            annotated.recycle()
        }
    }
    val text = formatReportText(note, now.toString(), diagnostics)
    val reportsDir = File(context.cacheDir, REPORTS_DIR)
    return writeReportZip(reportsDir, FILE_TIMESTAMP.format(now), text, png)
}

fun shareReportZip(context: Context, zipFile: File) {
    val uri = FileProvider.getUriForFile(context, "${context.packageName}.files", zipFile)
    val send = Intent(Intent.ACTION_SEND).apply {
        type = ZIP_MIME
        putExtra(Intent.EXTRA_STREAM, uri)
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    context.startActivity(Intent.createChooser(send, "Share report"))
}
