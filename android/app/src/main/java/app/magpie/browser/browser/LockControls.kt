package app.magpie.browser.browser

import android.app.Activity
import android.app.KeyguardManager
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricManager.Authenticators.BIOMETRIC_STRONG
import android.hardware.biometrics.BiometricManager.Authenticators.DEVICE_CREDENTIAL
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import android.os.SystemClock
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.RequiresApi
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.TextObfuscationMode
import androidx.compose.foundation.text.input.clearText
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.SecureFlagPolicy
import app.magpie.browser.address.BAR_HEIGHT
import app.magpie.browser.menu.Command
import app.magpie.browser.menu.Controller
import app.magpie.browser.menu.Item
import app.magpie.browser.privacy.Secret

@Composable
private fun PinDialog(setup: Boolean, dismiss: () -> Unit, submit: (String) -> String?) {
    Secret()
    val field = remember { TextFieldState() }
    val pin = field.text.toString()
    var first by remember { mutableStateOf<String?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    val title = when {
        !setup -> "Unlock Magpie"
        first == null -> "Set a 4-digit session PIN"
        else -> "Confirm session PIN"
    }
    val confirm = {
        when {
            setup && first == null -> first = pin
            setup && first != pin -> {
                first = null
                error = "PINs didn’t match. Try again."
            }
            else -> error = submit(pin)
        }
        field.clearText()
    }
    AlertDialog(
        properties = DialogProperties(securePolicy = SecureFlagPolicy.SecureOn),
        onDismissRequest = dismiss,
        title = { Text(title) },
        text = {
            Column {
                SecureTextField(
                    state = field,
                    inputTransformation = {
                        if (length > 4 || asCharSequence().any { it !in '0'..'9' }) revertAllChanges()
                    },
                    label = { Text("Session PIN") },
                    isError = error != null && pin.isEmpty(),
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.NumberPassword),
                    textObfuscationMode = TextObfuscationMode.Hidden,
                )
                error?.takeIf { pin.isEmpty() }?.let { Text(it, color = MaterialTheme.colorScheme.error) }
            }
        },
        confirmButton = {
            TextButton(onClick = confirm, enabled = validPin(pin)) {
                Text(if (!setup) "Unlock" else if (first == null) "Continue" else "Lock")
            }
        },
        dismissButton = { TextButton(onClick = dismiss) { Text("Cancel") } },
    )
}

@Composable
internal fun LockItem(controller: Controller, tab: Tab) {
    val context = LocalContext.current
    var setup by remember(tab) { mutableStateOf(false) }
    val lock = { pin: String? -> controller.leave { controller.browser.lockTab(tab, pin) } }
    Item(Icons.Outlined.Lock, "Show only this tab", onClick = {
        if (context.getSystemService(KeyguardManager::class.java)?.isDeviceSecure == true) lock(null) else setup = true
    })
    if (setup) PinDialog(true, { setup = false }) { pin -> lock(pin); null }
}

@RequiresApi(30)
private fun authenticate(context: android.content.Context, signal: CancellationSignal, result: (Boolean) -> Unit) {
    val methods = BIOMETRIC_STRONG or DEVICE_CREDENTIAL
    val manager = context.getSystemService(BiometricManager::class.java)
    val allowed = if (manager?.canAuthenticate(methods) == BiometricManager.BIOMETRIC_SUCCESS) methods else DEVICE_CREDENTIAL
    val prompt = BiometricPrompt.Builder(context).setTitle("Unlock Magpie").setAllowedAuthenticators(allowed).build()
    prompt.authenticate(signal, context.mainExecutor, object : BiometricPrompt.AuthenticationCallback() {
        override fun onAuthenticationSucceeded(value: BiometricPrompt.AuthenticationResult) = result(true)
        override fun onAuthenticationError(code: Int, message: CharSequence) = result(false)
    })
}

@Composable
private fun Unlock(browser: Browser) {
    val context = LocalContext.current
    val lock = browser.lock
    var entering by remember { mutableStateOf(false) }
    var signal by remember { mutableStateOf<CancellationSignal?>(null) }
    DisposableEffect(lock) { onDispose { signal?.cancel() } }
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) {
        browser.deviceResult(lock, it.resultCode == Activity.RESULT_OK)
    }
    val unavailable = { android.widget.Toast.makeText(context, "Device unlock unavailable", android.widget.Toast.LENGTH_SHORT).show() }
    IconButton(onClick = {
        if (!lock.usesDevice) {
            entering = true
            return@IconButton
        }
        val keyguard = context.getSystemService(KeyguardManager::class.java)
        if (keyguard?.isDeviceSecure != true) return@IconButton unavailable()
        try {
            if (Build.VERSION.SDK_INT >= 30) {
                val cancellation = CancellationSignal()
                signal = cancellation
                authenticate(context, cancellation) { confirmed ->
                    signal = null
                    if (!cancellation.isCanceled) browser.deviceResult(lock, confirmed)
                }
            } else {
                val intent = keyguard.createConfirmDeviceCredentialIntent("Unlock Magpie", null)
                if (intent == null) unavailable() else launcher.launch(intent)
            }
        } catch (failure: RuntimeException) {
            signal = null
            unavailable()
        }
    }, enabled = signal == null) { Icon(Icons.Outlined.Lock, "Unlock Magpie") }
    if (entering) PinDialog(false, { entering = false }) { pin ->
        val now = SystemClock.elapsedRealtime()
        browser.enterPin(pin, now)
        when {
            !browser.locked -> null
            browser.lock.retryAt > now -> "Try again in ${(browser.lock.retryAt - now + 999) / 1000} seconds."
            else -> "Incorrect PIN"
        }
    }
}

@Composable
internal fun LockedBar(controller: Controller) {
    Row(Modifier.fillMaxWidth().height(BAR_HEIGHT).padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        if (controller.browser.tab != null) {
            for (action in listOf(Command.Back, Command.Forward, Command.Reload)) {
                IconButton(onClick = { controller.run(action) }, enabled = controller.enabled(action)) {
                    Icon(controller.icon(action), controller.label(action))
                }
            }
        }
        Spacer(Modifier.weight(1f))
        Unlock(controller.browser)
    }
}
