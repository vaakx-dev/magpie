package app.magpie.browser.report

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import kotlin.math.sqrt

private const val EARTH_GRAVITY = 9.80665f
private const val DEFAULT_THRESHOLD_G = 2.0f
private const val DEFAULT_REQUIRED_PEAKS = 4
private const val DEFAULT_WINDOW_MS = 900L
private const val DEFAULT_MIN_REVERSAL_GAP_MS = 75L
private const val DEFAULT_MAX_REVERSAL_GAP_MS = 400L
private const val DEFAULT_COOLDOWN_MS = 2000L
private const val DEFAULT_MAX_REVERSAL_DOT = -0.6f
private const val DEFAULT_MIN_SAME_DIRECTION_DOT = 0.5f
private const val GRAVITY_TIME_CONSTANT_MS = 200f
private const val FILTER_RESET_GAP_MS = 500L

data class LinearAcceleration(val x: Float, val y: Float, val z: Float)

private sealed interface FilterState {
    data object Uninitialized : FilterState

    data class Tracking(
        val gravityX: Float,
        val gravityY: Float,
        val gravityZ: Float,
        val timestampMs: Long,
    ) : FilterState
}

class GravityFilter {
    private var state: FilterState = FilterState.Uninitialized

    fun filter(x: Float, y: Float, z: Float, nowMs: Long): LinearAcceleration {
        if (!x.isFinite() || !y.isFinite() || !z.isFinite()) return LinearAcceleration(0f, 0f, 0f)
        val current = state
        if (current !is FilterState.Tracking) {
            state = FilterState.Tracking(x, y, z, nowMs)
            return LinearAcceleration(0f, 0f, 0f)
        }
        val dtMs = nowMs - current.timestampMs
        if (dtMs < 0L || dtMs > FILTER_RESET_GAP_MS) {
            state = FilterState.Tracking(x, y, z, nowMs)
            return LinearAcceleration(0f, 0f, 0f)
        }
        val alpha = GRAVITY_TIME_CONSTANT_MS / (GRAVITY_TIME_CONSTANT_MS + dtMs.toFloat())
        val nextGravityX = alpha * current.gravityX + (1f - alpha) * x
        val nextGravityY = alpha * current.gravityY + (1f - alpha) * y
        val nextGravityZ = alpha * current.gravityZ + (1f - alpha) * z
        state = FilterState.Tracking(nextGravityX, nextGravityY, nextGravityZ, nowMs)
        return LinearAcceleration(x - nextGravityX, y - nextGravityY, z - nextGravityZ)
    }

    fun reset() {
        state = FilterState.Uninitialized
    }
}

private sealed interface DetectionState {
    data object Idle : DetectionState

    data class Tracking(
        val peaks: Int,
        val firstPeakMs: Long,
        val lastPeakMs: Long,
        val lastPeakG: Float,
        val dirX: Float,
        val dirY: Float,
        val dirZ: Float,
    ) : DetectionState
}

class ShakeDetector(
    private val thresholdG: Float = DEFAULT_THRESHOLD_G,
    private val requiredPeaks: Int = DEFAULT_REQUIRED_PEAKS,
    private val windowMs: Long = DEFAULT_WINDOW_MS,
    private val minReversalGapMs: Long = DEFAULT_MIN_REVERSAL_GAP_MS,
    private val maxReversalGapMs: Long = DEFAULT_MAX_REVERSAL_GAP_MS,
    private val cooldownMs: Long = DEFAULT_COOLDOWN_MS,
    private val maxReversalDot: Float = DEFAULT_MAX_REVERSAL_DOT,
    private val minSameDirectionDot: Float = DEFAULT_MIN_SAME_DIRECTION_DOT,
) {
    private var state: DetectionState = DetectionState.Idle
    private var lastTriggerMs: Long? = null

    fun record(x: Float, y: Float, z: Float, nowMs: Long): Boolean {
        if (!x.isFinite() || !y.isFinite() || !z.isFinite()) return false
        if (inCooldown(nowMs)) return false
        val magnitude = sqrt(x * x + y * y + z * z)
        val linearG = magnitude / EARTH_GRAVITY
        if (linearG < thresholdG || magnitude == 0f) return false
        val dirX = x / magnitude
        val dirY = y / magnitude
        val dirZ = z / magnitude
        return advance(nowMs, linearG, dirX, dirY, dirZ)
    }

    fun reset() {
        state = DetectionState.Idle
    }

    private fun inCooldown(nowMs: Long): Boolean {
        val previousTrigger = lastTriggerMs ?: return false
        if (nowMs < previousTrigger) {
            lastTriggerMs = null
            state = DetectionState.Idle
            return true
        }
        return nowMs - previousTrigger < cooldownMs
    }

    private fun advance(nowMs: Long, linearG: Float, dirX: Float, dirY: Float, dirZ: Float): Boolean {
        val current = state
        if (current !is DetectionState.Tracking) {
            return beginTracking(nowMs, linearG, dirX, dirY, dirZ)
        }
        if (nowMs < current.lastPeakMs) {
            state = DetectionState.Idle
            return false
        }
        val sinceLastPeak = nowMs - current.lastPeakMs
        val sinceFirstPeak = nowMs - current.firstPeakMs
        if (sinceLastPeak > maxReversalGapMs || sinceFirstPeak > windowMs) {
            return beginTracking(nowMs, linearG, dirX, dirY, dirZ)
        }
        val dot = dirX * current.dirX + dirY * current.dirY + dirZ * current.dirZ
        if (dot >= minSameDirectionDot) {
            if (linearG > current.lastPeakG) {
                state = current.copy(
                    firstPeakMs = if (current.peaks == 1) nowMs else current.firstPeakMs,
                    lastPeakMs = nowMs,
                    lastPeakG = linearG,
                    dirX = dirX,
                    dirY = dirY,
                    dirZ = dirZ,
                )
            }
            return false
        }
        if (dot > maxReversalDot || sinceLastPeak < minReversalGapMs) return false
        val nextPeaks = current.peaks + 1
        if (nextPeaks >= requiredPeaks) {
            state = DetectionState.Idle
            lastTriggerMs = nowMs
            return true
        }
        state = DetectionState.Tracking(nextPeaks, current.firstPeakMs, nowMs, linearG, dirX, dirY, dirZ)
        return false
    }

    private fun beginTracking(nowMs: Long, linearG: Float, dirX: Float, dirY: Float, dirZ: Float): Boolean {
        if (requiredPeaks <= 1) {
            state = DetectionState.Idle
            lastTriggerMs = nowMs
            return true
        }
        state = DetectionState.Tracking(1, nowMs, nowMs, linearG, dirX, dirY, dirZ)
        return false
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
        val linear = when (source) {
            AccelerationSource.Linear -> LinearAcceleration(event.values[0], event.values[1], event.values[2])
            AccelerationSource.Raw -> gravityFilter.filter(event.values[0], event.values[1], event.values[2], nowMs)
        }
        if (detector.record(linear.x, linear.y, linear.z, nowMs)) {
            onShake()
        }
    }

    override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) = Unit
}
