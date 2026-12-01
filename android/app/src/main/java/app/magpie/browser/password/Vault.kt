package app.magpie.browser.password

import android.content.Context
import app.magpie.browser.core.MagpieCore
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject

enum class Lock { Unavailable, SignedOut, Challenged, Locked, Unlocked }

enum class Method(val key: String, val label: String) {
    Authenticator("authenticator", "Authenticator"),
    Email("email", "Email"),
    YubiKey("yubiKey", "YubiKey"),
    NewDevice("newDevice", "New device"),
}

data class Status(
    val lock: Lock,
    val email: String = "",
    val methods: List<Method> = emptyList(),
    val error: String = "",
) {
    val signedIn: Boolean get() = lock == Lock.Locked || lock == Lock.Unlocked
}

data class Login(val id: String, val name: String, val username: String, val password: String, val totp: String)

enum class Server(val label: String, val address: String) {
    UnitedStates("bitwarden.com", "https://vault.bitwarden.com"),
    Europe("bitwarden.eu", "https://vault.bitwarden.eu"),
    SelfHosted("Self-hosted", ""),
}

private val LOCKS = mapOf(
    "signedOut" to Lock.SignedOut,
    "challenged" to Lock.Challenged,
    "locked" to Lock.Locked,
    "unlocked" to Lock.Unlocked,
)

private val METHODS = Method.entries.associateBy(Method::key)

private fun methods(array: JSONArray): List<Method> = (0 until array.length()).mapNotNull { METHODS[array.getString(it)] }

fun parseStatus(json: String): Status {
    val reply = JSONObject(json)
    return Status(
        lock = LOCKS[reply.optString("state")] ?: Lock.SignedOut,
        email = reply.optString("email"),
        methods = methods(reply.optJSONArray("methods") ?: JSONArray()),
        error = reply.optString("error"),
    )
}

fun parseLogins(json: String): List<Login> {
    val array = JSONArray(json)
    return (0 until array.length()).map { array.getJSONObject(it) }.map {
        Login(
            id = it.getString("id"),
            name = it.optString("name"),
            username = it.optString("username"),
            password = it.optString("password"),
            totp = it.optString("totp"),
        )
    }
}

fun parseCode(json: String): String = JSONObject(json).optString("code")

private const val NO_ANSWER = "Magpie's core library didn't answer. Try again"

private fun status(reply: String?): Status = reply?.let(::parseStatus) ?: Status(Lock.Unavailable, error = NO_ANSWER)

private fun logins(reply: String?): List<Login> = reply?.let(::parseLogins).orEmpty()

class Vault(context: Context) {
    private val savedKey = SavedKey(context)
    private val opening = Mutex()

    suspend fun status(): Status {
        if (!MagpieCore.loaded) return Status(Lock.Unavailable)
        return opening.withLock {
            core { savedKey.dropLegacy() }
            val status = core { status(MagpieCore.bitwardenStatus()) }
            if (status.lock == Lock.Locked) unlockWithSavedKey(status) else status
        }
    }

    suspend fun signIn(server: String, email: String, password: String): Status =
        keepingKey(core { status(MagpieCore.bitwardenSignIn(server, email, password)) })

    suspend fun answer(method: Method, code: String): Status =
        keepingKey(core { status(MagpieCore.bitwardenAnswer(method.key, code)) })

    suspend fun sendEmailCode(): Status = core { status(MagpieCore.bitwardenSendEmailCode()) }

    suspend fun unlock(password: String): Status = keepingKey(core { status(MagpieCore.bitwardenUnlock(password)) })

    suspend fun lock(): Status = core {
        savedKey.forget()
        status(MagpieCore.bitwardenLock())
    }

    suspend fun signOut(): Status = core {
        savedKey.forget()
        status(MagpieCore.bitwardenSignOut())
    }

    private suspend fun keepingKey(status: Status): Status {
        if (status.lock == Lock.Unlocked) core { saveKey() }
        return status
    }

    private fun saveKey() {
        val key = MagpieCore.bitwardenKey() ?: return
        try {
            savedKey.save(key)
        } finally {
            key.fill(0)
        }
    }

    private suspend fun unlockWithSavedKey(locked: Status): Status {
        val status = core { savedKey.open()?.let { key -> unlockWith(key) } } ?: return locked
        if (status.lock == Lock.Unlocked) return status
        if (status.lock == Lock.Locked) core { savedKey.forget() }
        return status.copy(error = "")
    }

    private fun unlockWith(key: ByteArray): Status = try {
        status(MagpieCore.bitwardenUnlockWithKey(key))
    } finally {
        key.fill(0)
    }

    suspend fun offers(url: String): Boolean = worthOffering(status().lock, matches(url))

    suspend fun matches(url: String): List<Login> = core { logins(MagpieCore.bitwardenMatches(url)) }

    suspend fun search(query: String): List<Login> = core { logins(MagpieCore.bitwardenSearch(query)) }

    suspend fun totp(secret: String): String = core { MagpieCore.bitwardenTotp(secret)?.let(::parseCode).orEmpty() }

    suspend fun generatePassword(): String? = core { MagpieCore.bitwardenGeneratePassword() }

    private suspend fun <T> core(call: () -> T): T = withContext(Dispatchers.IO) { call() }
}
