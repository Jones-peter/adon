package dev.adon.host

import android.view.Surface

internal object AdonNative {
    init {
        runCatching { System.loadLibrary("python3.13") }
        System.loadLibrary("adon_android")
    }

    external fun nativeCreate(assetsDir: String, screenName: String): Long
    external fun nativeDestroy(handle: Long)

    external fun nativeOnSurfaceCreated(handle: Long, surface: Surface, width: Int, height: Int, density: Float)
    external fun nativeOnSurfaceChanged(handle: Long, width: Int, height: Int, density: Float)
    external fun nativeOnSurfaceDestroyed(handle: Long)

    external fun nativeOnTouch(
        handle: Long,
        action: Int,
        pointerId: Int,
        x: Float,
        y: Float,
        timeSec: Double,
    )

    external fun nativeOnInsetsChanged(
        handle: Long,
        top: Float,
        right: Float,
        bottom: Float,
        left: Float,
        imeBottom: Float,
    )

    external fun nativeOnBackPressed(handle: Long): Boolean
    external fun nativeOnPause(handle: Long)
    external fun nativeOnResume(handle: Long)
    external fun nativeRenderFrame(handle: Long, dtSec: Float): Boolean
}
