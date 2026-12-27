package app.magpie.browser.browser

import app.magpie.browser.address.Incoming
import app.magpie.browser.menu.Command
import java.security.MessageDigest
import java.security.SecureRandom
import java.util.Base64

private const val DEVICE = "device"
private const val RETRY_DELAY_MS = 30_000L

internal fun validPin(pin: String) = pin.length == 4 && pin.all { it in '0'..'9' }

private fun verifier(salt: String, pin: String): String {
    val bytes = MessageDigest.getInstance("SHA-256").digest((salt + pin).toByteArray())
    return "$salt:${Base64.getEncoder().encodeToString(bytes)}"
}

internal class TabLock private constructor(
    val token: String?,
    val tabId: Long?,
    private val failures: Int = 0,
    val retryAt: Long = 0,
) {
    val active get() = token != null
    val usesDevice get() = token == DEVICE

    fun lock(id: Long, pin: String?): TabLock {
        if (active) return this
        if (pin == null) return TabLock(DEVICE, id)
        if (!validPin(pin)) return this
        val salt = ByteArray(16).also(SecureRandom()::nextBytes)
        return TabLock(verifier(Base64.getEncoder().encodeToString(salt), pin), id)
    }

    fun deviceResult(confirmed: Boolean) = if (usesDevice && confirmed) unlocked else this

    fun enter(pin: String, now: Long): TabLock {
        if (token == null || usesDevice || !validPin(pin) || now < retryAt) return this
        if (verifier(token.substringBefore(':'), pin) == token) return unlocked
        if (failures >= 4) return TabLock(token, tabId, retryAt = now + RETRY_DELAY_MS)
        return TabLock(token, tabId, failures + 1)
    }

    fun allows(command: Command) = !active || command == Command.Back || command == Command.Forward || command == Command.Reload

    fun accepts(incoming: Incoming): Incoming? = incoming.takeUnless { active }

    fun visible(id: Long) = !active || id == tabId

    companion object {
        private val unlocked = TabLock(null, null)
        fun restore(token: String?) = if (token == null) unlocked else TabLock(token, null)
    }
}
