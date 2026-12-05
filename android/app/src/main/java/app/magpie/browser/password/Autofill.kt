package app.magpie.browser.password

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import app.magpie.browser.browser.Tab
import app.magpie.browser.clipboard.Content
import app.magpie.browser.clipboard.copy
import app.magpie.browser.settings.Settings
import app.magpie.browser.theme.Toast
import app.magpie.browser.theme.host
import java.net.URI
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

private const val CODE_GROUP = 3

fun spaced(digits: String): String = digits.chunked(CODE_GROUP).joinToString(" ")

fun origin(url: String): String = runCatching { URI(url).let { URI(it.scheme, null, it.host, it.port, null, null, null) }.toString() }.getOrDefault(url)

class Autofill(
    private val context: Context,
    private val vault: Vault,
    private val settings: Settings,
    private val toast: Toast,
    private val scope: CoroutineScope,
) {
    private val generator = Generator(context)

    var prompt by mutableStateOf<Change?>(null)
        private set

    fun generate(): String = generator.generate(settings.generator)

    fun fill(tab: Tab, login: Login) {
        tab.fill(login.username, login.password)
        scope.launch { announceFill(login) }
    }

    fun fillNewPassword(tab: Tab) {
        tab.fillNewPassword(generate())
        toast.show("Filled a strong password")
    }

    fun copy(label: String, secret: String) {
        copy(context, label, secret, Content.Secret)
        toast.show("Copied ${label.lowercase()}")
    }

    fun copyCode(login: Login) {
        scope.launch {
            val code = vault.totp(login.totp) ?: return@launch
            copy(context, "Verification code", code.digits, Content.Secret)
            toast.show("Copied code ${spaced(code.digits)}")
        }
    }

    fun submitted(submission: Submission) {
        if (settings.passwordService != Service.BuiltIn || host(submission.page) in settings.neverSaveSites) return
        scope.launch {
            if (vault.status().lock != Lock.Unlocked) return@launch
            change(submission, vault.matches(submission.page))?.let { prompt = it }
        }
    }

    suspend fun save(login: NewLogin): String {
        val error = vault.create(login).error
        if (error.isEmpty()) finish("Saved ${login.name} to Bitwarden")
        return error
    }

    suspend fun update(login: Login, password: String): String {
        val error = vault.changePassword(login, password).error
        if (error.isEmpty()) finish("Updated password for ${login.name}")
        return error
    }

    fun neverSaveOn(page: String) {
        settings.neverSaveSites += host(page)
        dismiss()
        toast.show("Won't offer to save on ${host(page)}")
    }

    fun dismiss() {
        prompt = null
    }

    private fun finish(message: String) {
        dismiss()
        toast.show(message)
    }

    private suspend fun announceFill(login: Login) {
        val code = login.totp.takeIf(String::isNotEmpty)?.let { vault.totp(it) }
        if (code == null) return toast.show("Filled ${login.name}")
        copy(context, "Verification code", code.digits, Content.Secret)
        toast.show("Filled ${login.name} · code ${spaced(code.digits)} copied")
    }
}
