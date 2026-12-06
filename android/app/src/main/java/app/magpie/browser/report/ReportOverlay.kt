package app.magpie.browser.report

import androidx.compose.runtime.Composable
import app.magpie.browser.settings.Settings

@Composable
fun ReportOverlay(reporter: Reporter, settings: Settings) {
    when (reporter.step) {
        ReportStep.Prompt -> PromptSheet(onReport = reporter::openMarkup, onDismiss = reporter::dismiss)
        ReportStep.Markup -> MarkupEditor(reporter, onNext = reporter::openDetails, onClose = reporter::dismiss)
        ReportStep.Details -> DetailsScreen(reporter, settings, onBackToMarkup = reporter::openMarkup, onDone = reporter::dismiss)
        null -> Unit
    }
}
