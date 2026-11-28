package dev.adon.host

import android.view.Surface

object AdonNative {
    init {
        runCatching { System.loadLibrary("python3.13") }
        System.loadLibrary("adon_android")
    }

    @JvmStatic
    external fun nativeCreate(assetsDir: String, screenName: String): Long

    @JvmStatic
    external fun nativeDestroy(handle: Long)

    @JvmStatic
    external fun nativeOnSurfaceCreated(
        handle: Long,
        surface: Surface,
        width: Int,
        height: Int,
        density: Float,
    ): String?

    @JvmStatic
    external fun nativeOnSurfaceChanged(handle: Long, width: Int, height: Int, density: Float)

    @JvmStatic
    external fun nativeOnSurfaceDestroyed(handle: Long)

    @JvmStatic
    external fun nativeOnTouch(
        handle: Long,
        action: Int,
        pointerId: Int,
        x: Float,
        y: Float,
        timeSec: Double,
    )

    @JvmStatic
    external fun nativeOnInsetsChanged(
        handle: Long,
        top: Float,
        right: Float,
        bottom: Float,
        left: Float,
        imeBottom: Float,
    )

    @JvmStatic
    external fun nativeOnBackPressed(handle: Long): Boolean

    @JvmStatic
    external fun nativeOnPause(handle: Long)

    @JvmStatic
    external fun nativeOnResume(handle: Long)

    @JvmStatic
    external fun nativeRenderFrame(handle: Long, dtSec: Float): Boolean
}
