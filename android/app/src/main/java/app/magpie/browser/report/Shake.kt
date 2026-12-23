package app.magpie.browser.report

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import kotlin.math.sqrt

private const val EARTH_GRAVITY = 9.80665f
private const val THRESHOLD_G = 2.0f
private const val REQUIRED_PEAKS = 4
private const val WINDOW_MS = 900L
private const val MIN_REVERSAL_GAP_MS = 75L
private const val MAX_REVERSAL_GAP_MS = 400L
private const val COOLDOWN_MS = 2000L
private const val MAX_REVERSAL_DOT = -0.6f
private const val MIN_SAME_DIRECTION_DOT = 0.5f
private const val GRAVITY_TIME_CONSTANT_MS = 200f
private const val FILTER_RESET_GAP_MS = 500L

private enum class FilterPhase { Uninitialized, Tracking }

class GravityFilter {
    private var phase = FilterPhase.Uninitialized
    private var gravityX = 0f
    private var gravityY = 0f
    private var gravityZ = 0f
    private var lastTimestampMs = 0L

    var linearX = 0f
        private set
    var linearY = 0f
        private set
    var linearZ = 0f
        private set

    fun update(x: Float, y: Float, z: Float, nowMs: Long) {
        if (!x.isFinite() || !y.isFinite() || !z.isFinite()) {
            clearLinear()
            return
        }
        if (phase == FilterPhase.Uninitialized) {
            seed(x, y, z, nowMs)
            return
        }
        val dtMs = nowMs - lastTimestampMs
        if (dtMs < 0L || dtMs > FILTER_RESET_GAP_MS) {
            seed(x, y, z, nowMs)
            return
        }
        val alpha = GRAVITY_TIME_CONSTANT_MS / (GRAVITY_TIME_CONSTANT_MS + dtMs.toFloat())
        gravityX = alpha * gravityX + (1f - alpha) * x
        gravityY = alpha * gravityY + (1f - alpha) * y
        gravityZ = alpha * gravityZ + (1f - alpha) * z
        lastTimestampMs = nowMs
        linearX = x - gravityX
        linearY = y - gravityY
        linearZ = z - gravityZ
    }

    fun reset() {
        phase = FilterPhase.Uninitialized
        clearLinear()
    }

    private fun seed(x: Float, y: Float, z: Float, nowMs: Long) {
        phase = FilterPhase.Tracking
        gravityX = x
        gravityY = y
        gravityZ = z
        lastTimestampMs = nowMs
        clearLinear()
    }

    private fun clearLinear() {
        linearX = 0f
        linearY = 0f
        linearZ = 0f
    }
}

private enum class DetectorPhase { Idle, Tracking, Cooldown }

class ShakeDetector {
    private var phase = DetectorPhase.Idle
    private val peakTimesMs = LongArray(REQUIRED_PEAKS)
    private var peaks = 0
    private var lastPeakG = 0f
    private var dirX = 0f
    private var dirY = 0f
    private var dirZ = 0f
    private var lastTriggerMs = 0L

    fun record(x: Float, y: Float, z: Float, nowMs: Long): Boolean {
        if (!x.isFinite() || !y.isFinite() || !z.isFinite()) return false
        if (phase == DetectorPhase.Cooldown) {
            if (nowMs < lastTriggerMs) {
                phase = DetectorPhase.Idle
                return false
            }
            if (nowMs - lastTriggerMs < COOLDOWN_MS) return false
            phase = DetectorPhase.Idle
        }
        val magnitude = sqrt(x * x + y * y + z * z)
        val linearG = magnitude / EARTH_GRAVITY
        if (linearG < THRESHOLD_G || magnitude == 0f) return false
        val nextDirX = x / magnitude
        val nextDirY = y / magnitude
        val nextDirZ = z / magnitude
        if (phase == DetectorPhase.Idle) {
            beginTracking(nowMs, linearG, nextDirX, nextDirY, nextDirZ)
            return false
        }
        return advanceTracking(nowMs, linearG, nextDirX, nextDirY, nextDirZ)
    }

    fun reset() {
        if (phase == DetectorPhase.Tracking) {
            phase = DetectorPhase.Idle
            peaks = 0
        }
    }

    private fun beginTracking(nowMs: Long, linearG: Float, nextDirX: Float, nextDirY: Float, nextDirZ: Float) {
        phase = DetectorPhase.Tracking
        peakTimesMs[0] = nowMs
        peaks = 1
        lastPeakG = linearG
        dirX = nextDirX
        dirY = nextDirY
        dirZ = nextDirZ
    }

    private fun advanceTracking(
        nowMs: Long,
        linearG: Float,
        nextDirX: Float,
        nextDirY: Float,
        nextDirZ: Float,
    ): Boolean {
        val lastPeakMs = peakTimesMs[peaks - 1]
        if (nowMs < lastPeakMs) {
            phase = DetectorPhase.Idle
            peaks = 0
            return false
        }
        val sinceLastPeak = nowMs - lastPeakMs
        if (sinceLastPeak > MAX_REVERSAL_GAP_MS) {
            beginTracking(nowMs, linearG, nextDirX, nextDirY, nextDirZ)
            return false
        }
        val dot = nextDirX * dirX + nextDirY * dirY + nextDirZ * dirZ
        if (dot >= MIN_SAME_DIRECTION_DOT) {
            if (sinceLastPeak >= MIN_REVERSAL_GAP_MS) {
                if (peaks == 1) beginTracking(nowMs, linearG, nextDirX, nextDirY, nextDirZ)
                return false
            }
            if (linearG > lastPeakG) {
                peakTimesMs[peaks - 1] = nowMs
                lastPeakG = linearG
                dirX = nextDirX
                dirY = nextDirY
                dirZ = nextDirZ
            }
            return false
        }
        if (dot > MAX_REVERSAL_DOT || sinceLastPeak < MIN_REVERSAL_GAP_MS) return false
        dropExpiredPeaks(nowMs)
        peakTimesMs[peaks] = nowMs
        peaks++
        if (peaks >= REQUIRED_PEAKS) {
            phase = DetectorPhase.Cooldown
            peaks = 0
            lastTriggerMs = nowMs
            return true
        }
        lastPeakG = linearG
        dirX = nextDirX
        dirY = nextDirY
        dirZ = nextDirZ
        return false
    }

    private fun dropExpiredPeaks(nowMs: Long) {
        var dropped = 0
        while (dropped < peaks && nowMs - peakTimesMs[dropped] > WINDOW_MS) {
            dropped++
        }
        if (dropped == 0) return
        val remaining = peaks - dropped
        for (index in 0 until remaining) {
            peakTimesMs[index] = peakTimesMs[index + dropped]
        }
        peaks = remaining
    }
}

private enum class AccelerationSource { Linear, Raw }

class ShakeListener(
    context: Context,
    private val onShake: () -> Unit,
) : SensorEventListener {
    private val manager = context.getSystemService(SensorManager::class.java)
    private val sensor: Sensor?
    private val source: AccelerationSource
    private val gravityFilter = GravityFilter()
    private val detector = ShakeDetector()
    private var active = false

    init {
        val linear = manager?.getDefaultSensor(Sensor.TYPE_LINEAR_ACCELERATION)
        if (linear != null) {
            sensor = linear
            source = AccelerationSource.Linear
        } else {
            sensor = manager?.getDefaultSensor(Sensor.TYPE_ACCELEROMETER)
            source = AccelerationSource.Raw
        }
    }

    fun start() {
        val targetSensor = sensor
        if (active || manager == null || targetSensor == null) return
        gravityFilter.reset()
        detector.reset()
        active = manager.registerListener(this, targetSensor, SensorManager.SENSOR_DELAY_GAME)
    }

    fun stop() {
        if (!active || manager == null) return
        manager.unregisterListener(this)
        active = false
        gravityFilter.reset()
        detector.reset()
    }

    override fun onSensorChanged(event: SensorEvent) {
        if (event.values.size < 3) return
        val nowMs = event.timestamp / 1_000_000L
        val triggered = when (source) {
            AccelerationSource.Linear -> detector.record(event.values[0], event.values[1], event.values[2], nowMs)
            AccelerationSource.Raw -> {
                gravityFilter.update(event.values[0], event.values[1], event.values[2], nowMs)
                detector.record(gravityFilter.linearX, gravityFilter.linearY, gravityFilter.linearZ, nowMs)
            }
        }
        if (triggered) onShake()
    }

    override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) = Unit
}
