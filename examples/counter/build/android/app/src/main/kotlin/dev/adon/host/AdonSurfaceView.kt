package dev.adon.host

import android.annotation.SuppressLint
import android.content.Context
import android.util.Log
import android.view.Choreographer
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

@SuppressLint("ViewConstructor")
class AdonSurfaceView(
    context: Context,
    private val nativeHandle: Long,
    private val onGpuError: (String) -> Unit = {},
) : SurfaceView(context), SurfaceHolder.Callback, Choreographer.FrameCallback {

    private var surfaceReady = false
    private var paused = false
    private var lastFrameNanos = 0L

    init {
        holder.addCallback(this)
        isFocusable = true
        isFocusableInTouchMode = true

        ViewCompat.setOnApplyWindowInsetsListener(this) { _, insets ->
            if (nativeHandle == 0L) {
                return@setOnApplyWindowInsetsListener insets
            }
            val sys = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
            val ime = insets.getInsets(WindowInsetsCompat.Type.ime())
            val d = resources.displayMetrics.density.coerceAtLeast(0.5f)
            AdonNative.nativeOnInsetsChanged(
                nativeHandle,
                sys.top / d,
                sys.right / d,
                sys.bottom / d,
                sys.left / d,
                ime.bottom / d,
            )
            requestNextFrame()
            insets
        }
    }

    private fun attachSurface(holder: SurfaceHolder, width: Int, height: Int, source: String) {
        val density = resources.displayMetrics.density
        runCatching {
            AdonNative.nativeOnSurfaceCreated(nativeHandle, holder.surface, width, height, density)
        }.onSuccess { gpuErr ->
            if (gpuErr == null) {
                surfaceReady = true
            } else {
                surfaceReady = false
                Log.e("adon", "$source GPU init error: $gpuErr")
                post { onGpuError(gpuErr) }
            }
        }.onFailure { err ->
            surfaceReady = false
            val msg = "${err::class.java.simpleName}: ${err.message ?: "unknown error"}"
            Log.e("adon", "$source failed", err)
            post { onGpuError(msg) }
        }
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        val frame = holder.surfaceFrame
        if (nativeHandle != 0L && frame.width() > 0 && frame.height() > 0) {
            attachSurface(holder, frame.width(), frame.height(), "surfaceCreated")
            lastFrameNanos = 0L
            requestNextFrame()
        }
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        if (nativeHandle == 0L || width <= 0 || height <= 0) {
            return
        }
        val density = resources.displayMetrics.density
        if (!surfaceReady) {
            attachSurface(holder, width, height, "surfaceChanged")
        } else {
            AdonNative.nativeOnSurfaceChanged(nativeHandle, width, height, density)
        }
        lastFrameNanos = 0L
        requestNextFrame()
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        surfaceReady = false
        Choreographer.getInstance().removeFrameCallback(this)
        if (nativeHandle != 0L) {
            AdonNative.nativeOnSurfaceDestroyed(nativeHandle)
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        if (nativeHandle == 0L) {
            return false
        }
        val idx = event.actionIndex
        val pointerId = event.getPointerId(idx)
        val x = event.getX(idx)
        val y = event.getY(idx)
        val timeSec = event.eventTime / 1000.0

        val nativeAction = when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> 0
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> 1
            MotionEvent.ACTION_MOVE -> 2
            else -> 3
        }
        AdonNative.nativeOnTouch(nativeHandle, nativeAction, pointerId, x, y, timeSec)
        requestNextFrame()
        return true
    }

    fun onHostPause() {
        paused = true
        Choreographer.getInstance().removeFrameCallback(this)
    }

    fun onHostResume() {
        paused = false
        lastFrameNanos = 0L
        if (surfaceReady) {
            requestNextFrame()
        }
    }

    private fun requestNextFrame() {
        if (surfaceReady && !paused) {
            Choreographer.getInstance().postFrameCallback(this)
        }
    }

    override fun doFrame(frameTimeNanos: Long) {
        if (!surfaceReady || paused || nativeHandle == 0L) {
            return
        }
        val dt = if (lastFrameNanos == 0L) {
            1f / 60f
        } else {
            ((frameTimeNanos - lastFrameNanos).coerceIn(1_000_000L, 50_000_000L) / 1_000_000_000f)
        }
        lastFrameNanos = frameTimeNanos

        val keepAnimating = AdonNative.nativeRenderFrame(nativeHandle, dt)
        if (keepAnimating) {
            requestNextFrame()
        }
    }
}
