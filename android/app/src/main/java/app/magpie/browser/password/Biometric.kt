package app.magpie.browser.password

import android.app.Activity
import android.content.Context
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricManager.Authenticators.BIOMETRIC_STRONG
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import androidx.annotation.RequiresApi
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.util.readBytes
import androidx.core.util.writeBytes
import java.io.File
import java.io.IOException
import java.security.GeneralSecurityException
import java.security.Key
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.spec.GCMParameterSpec
import kotlin.coroutines.resume
import kotlinx.coroutines.suspendCancellableCoroutine

private const val KEYSTORE = "AndroidKeyStore"
private const val KEY_ALIAS = "magpie.vault.biometrics"
private const val KEY_FILE = "vault-biometrics.key"
private const val TRANSFORMATION = "AES/GCM/NoPadding"
private const val KEY_BITS = 256
private const val TAG_BITS = 128
private const val IV_BYTES = 12
private const val ENROLL_TITLE = "Turn on biometric unlock"
private const val UNLOCK_TITLE = "Unlock Bitwarden"
private const val FALLBACK = "Use master password"

private fun keyStore(): KeyStore = KeyStore.getInstance(KEYSTORE).apply { load(null) }

@RequiresApi(Build.VERSION_CODES.R)
private fun freshKey(): Key {
    val spec = KeyGenParameterSpec.Builder(KEY_ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
        .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
        .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
        .setKeySize(KEY_BITS)
        .setUserAuthenticationRequired(true)
        .setUserAuthenticationParameters(0, KeyProperties.AUTH_BIOMETRIC_STRONG)
        .setInvalidatedByBiometricEnrollment(true)
        .build()
    return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE).apply { init(spec) }.generateKey()
}

@RequiresApi(Build.VERSION_CODES.R)
private suspend fun authenticate(activity: Activity, cipher: Cipher, title: String): Cipher? =
    suspendCancellableCoroutine { continuation ->
        val cancel = CancellationSignal()
        continuation.invokeOnCancellation { cancel.cancel() }
        val finish = { result: Cipher? -> if (continuation.isActive) continuation.resume(result) }
        val prompt = BiometricPrompt.Builder(activity)
            .setTitle(title)
            .setAllowedAuthenticators(BIOMETRIC_STRONG)
            .setNegativeButton(FALLBACK, activity.mainExecutor) { _, _ -> finish(null) }
            .build()
        val callback = object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) = finish(result.cryptoObject.cipher)

            override fun onAuthenticationError(errorCode: Int, errString: CharSequence) = finish(null)
        }
        prompt.authenticate(BiometricPrompt.CryptoObject(cipher), cancel, activity.mainExecutor, callback)
    }

class Biometric(private val context: Context) {
    private val file = AtomicFile(File(context.filesDir, KEY_FILE))

    var enrolled by mutableStateOf(file.baseFile.exists())
        private set

    val available: Boolean
        get() = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R &&
            context.getSystemService(BiometricManager::class.java)?.canAuthenticate(BIOMETRIC_STRONG) == BiometricManager.BIOMETRIC_SUCCESS

    suspend fun enroll(activity: Activity, key: ByteArray): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) return false
        val cipher = sealing() ?: return false
        val unlocked = authenticate(activity, cipher, ENROLL_TITLE) ?: return false
        file.writeBytes(unlocked.iv + unlocked.doFinal(key))
        enrolled = true
        return true
    }

    suspend fun open(activity: Activity): ByteArray? {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) return null
        val sealed = sealed() ?: return null
        val cipher = opening(sealed) ?: return null
        val unlocked = authenticate(activity, cipher, UNLOCK_TITLE) ?: return null
        return unlocked.doFinal(sealed, IV_BYTES, sealed.size - IV_BYTES)
    }

    fun forget() {
        file.delete()
        runCatching { keyStore().deleteEntry(KEY_ALIAS) }
        enrolled = false
    }

    @RequiresApi(Build.VERSION_CODES.R)
    private fun sealing(): Cipher? = try {
        Cipher.getInstance(TRANSFORMATION).apply { init(Cipher.ENCRYPT_MODE, freshKey()) }
    } catch (unavailable: GeneralSecurityException) {
        null
    }

    private fun opening(sealed: ByteArray): Cipher? = try {
        val key = keyStore().getKey(KEY_ALIAS, null)
        Cipher.getInstance(TRANSFORMATION).apply { init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(TAG_BITS, sealed, 0, IV_BYTES)) }
    } catch (invalidated: KeyPermanentlyInvalidatedException) {
        null.also { forget() }
    } catch (unavailable: GeneralSecurityException) {
        null
    }

    private fun sealed(): ByteArray? = try {
        file.readBytes().takeIf { it.size > IV_BYTES }
    } catch (missing: IOException) {
        null
    }
}
