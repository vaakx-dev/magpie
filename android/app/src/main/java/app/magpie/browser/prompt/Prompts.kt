package app.magpie.browser.prompt

import androidx.compose.runtime.mutableStateListOf
import org.mozilla.geckoview.GeckoResult
import org.mozilla.geckoview.GeckoSession
import org.mozilla.geckoview.GeckoSession.PromptDelegate.AlertPrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.AuthPrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.BasePrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.BeforeUnloadPrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.ButtonPrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.ChoicePrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.FilePrompt
import org.mozilla.geckoview.GeckoSession.PromptDelegate.PromptInstanceDelegate
import org.mozilla.geckoview.GeckoSession.PromptDelegate.PromptResponse
import org.mozilla.geckoview.GeckoSession.PromptDelegate.TextPrompt

class Prompt(
    val request: BasePrompt,
    private val result: GeckoResult<PromptResponse>,
    private val done: (Prompt) -> Unit,
    val escape: DialogLimit?,
) {
    fun answer(response: PromptResponse) {
        done(this)
        result.complete(response)
    }

    fun dismiss() = answer(request.dismiss())
}

class Prompts(private val locked: () -> Boolean = { false }) : GeckoSession.PromptDelegate {
    private val waiting = mutableStateListOf<Prompt>()
    private val limit = DialogLimit()

    val current: Prompt? get() = waiting.firstOrNull()

    fun newPage() = limit.reset()

    fun clear() {
        waiting.clear()
        limit.reset()
    }

    private fun ask(request: BasePrompt, escape: DialogLimit? = null): GeckoResult<PromptResponse> {
        val result = GeckoResult<PromptResponse>()
        val prompt = Prompt(request, result, waiting::remove, escape)
        request.delegate = object : PromptInstanceDelegate {
            override fun onPromptDismiss(prompt: BasePrompt) {
                waiting.removeAll { it.request == prompt }
            }
        }
        waiting += prompt
        return result
    }

    private fun askFromScript(request: BasePrompt): GeckoResult<PromptResponse> {
        if (!limit.admit()) return GeckoResult.fromValue(request.dismiss())
        return ask(request, limit.takeIf { it.repeating })
    }

    override fun onAlertPrompt(session: GeckoSession, prompt: AlertPrompt) = askFromScript(prompt)

    override fun onButtonPrompt(session: GeckoSession, prompt: ButtonPrompt) = askFromScript(prompt)

    override fun onTextPrompt(session: GeckoSession, prompt: TextPrompt) = askFromScript(prompt)

    override fun onAuthPrompt(session: GeckoSession, prompt: AuthPrompt) = ask(prompt)

    override fun onBeforeUnloadPrompt(session: GeckoSession, prompt: BeforeUnloadPrompt) = ask(prompt)

    override fun onChoicePrompt(session: GeckoSession, prompt: ChoicePrompt) = ask(prompt)

    override fun onFilePrompt(session: GeckoSession, prompt: FilePrompt) =
        if (locked()) GeckoResult.fromValue(prompt.dismiss()) else ask(prompt)
}
