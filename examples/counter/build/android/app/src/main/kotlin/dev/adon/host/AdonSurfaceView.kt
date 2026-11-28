package dev.adon.host

import android.annotation.SuppressLint
import android.content.Context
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
) : SurfaceView(context), SurfaceHolder.Callback, Choreographer.FrameCallback {

    private var surfaceReady = false
    private var paused = false
    private var lastFrameNanos = 0L

    init {
        holder.addCallback(this)
        isFocusable = true
        isFocusableInTouchMode = true

        ViewCompat.setOnApplyWindowInsetsListener(this) { _, insets ->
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

    override fun surfaceCreated(holder: SurfaceHolder) {
        val frame = holder.surfaceFrame
        val density = resources.displayMetrics.density
        AdonNative.nativeOnSurfaceCreated(nativeHandle, holder.surface, frame.width().coerceAtLeast(1), frame.height().coerceAtLeast(1), density)
        surfaceReady = true
        lastFrameNanos = 0L
        requestNextFrame()
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        val density = resources.displayMetrics.density
        AdonNative.nativeOnSurfaceChanged(nativeHandle, width.coerceAtLeast(1), height.coerceAtLeast(1), density)
        requestNextFrame()
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        surfaceReady = false
        Choreographer.getInstance().removeFrameCallback(this)
        AdonNative.nativeOnSurfaceDestroyed(nativeHandle)
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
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
        if (!surfaceReady || paused) {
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
