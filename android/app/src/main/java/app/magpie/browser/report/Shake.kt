package app.magpie.browser.report

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import kotlin.math.sqrt

private const val EARTH_GRAVITY = 9.80665f
private const val DEFAULT_THRESHOLD_G = 2.2f
private const val DEFAULT_REQUIRED_PEAKS = 2
private const val DEFAULT_WINDOW_MS = 700L
private const val DEFAULT_COOLDOWN_MS = 2000L
private const val DEFAULT_PEAK_GAP_MS = 120L
private const val NEVER = Long.MIN_VALUE / 4

class ShakeDetector(
    private val thresholdG: Float = DEFAULT_THRESHOLD_G,
    private val requiredPeaks: Int = DEFAULT_REQUIRED_PEAKS,
    private val windowMs: Long = DEFAULT_WINDOW_MS,
    private val cooldownMs: Long = DEFAULT_COOLDOWN_MS,
    private val peakGapMs: Long = DEFAULT_PEAK_GAP_MS,
) {
    private var peaks = 0
    private var firstPeakMs = NEVER
    private var lastPeakMs = NEVER
    private var lastTriggerMs = NEVER

    fun record(x: Float, y: Float, z: Float, nowMs: Long): Boolean {
        val gForce = sqrt(x * x + y * y + z * z) / EARTH_GRAVITY
        if (gForce < thresholdG) return false
        if (nowMs - lastTriggerMs < cooldownMs) return false
        if (nowMs - lastPeakMs < peakGapMs) return false
        if (peaks == 0 || nowMs - firstPeakMs > windowMs) {
            peaks = 1
            firstPeakMs = nowMs
        } else {
            peaks++
        }
        lastPeakMs = nowMs
        if (peaks < requiredPeaks) return false
        peaks = 0
        firstPeakMs = NEVER
        lastTriggerMs = nowMs
        return true
    }

    fun reset() {
        peaks = 0
        firstPeakMs = NEVER
        lastPeakMs = NEVER
    }
}

class ShakeListener(
    context: Context,
    private val onShake: () -> Unit,
) : SensorEventListener {
    private val manager = context.getSystemService(SensorManager::class.java)
    private val accelerometer = manager?.getDefaultSensor(Sensor.TYPE_ACCELEROMETER)
    private val detector = ShakeDetector()
    private var active = false

    fun start() {
        if (active || manager == null || accelerometer == null) return
        detector.reset()
        active = manager.registerListener(this, accelerometer, SensorManager.SENSOR_DELAY_GAME)
    }

    fun stop() {
        if (!active || manager == null) return
        manager.unregisterListener(this)
        active = false
        detector.reset()
    }

    override fun onSensorChanged(event: SensorEvent) {
        if (event.values.size < 3) return
        val nowMs = event.timestamp / 1_000_000L
        if (detector.record(event.values[0], event.values[1], event.values[2], nowMs)) {
            onShake()
        }
    }

    override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) = Unit
}
