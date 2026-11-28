package dev.adon.host

import android.graphics.Color
import android.os.Bundle
import android.system.Os
import android.util.Log
import android.view.Gravity
import android.widget.TextView
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.core.view.WindowCompat
import java.io.File
import java.util.zip.ZipInputStream

class AdonActivity : ComponentActivity() {
    private var nativeHandle: Long = 0L
    private var surfaceView: AdonSurfaceView? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        WindowCompat.setDecorFitsSystemWindows(window, false)

        val initError = runCatching {
            val adonRoot = stageAssetsIfNeeded()
            configurePythonEnv(adonRoot)
            nativeHandle = AdonNative.nativeCreate(adonRoot.absolutePath, "index")
            if (nativeHandle == 0L) {
                "AdonNative.nativeCreate returned 0 (check logcat tag `adon-engine`)"
            } else {
                null
            }
        }.getOrElse { err ->
            Log.e("adon", "Failed to initialize adon native host", err)
            "${err::class.java.simpleName}: ${err.message}"
        }

        if (initError != null || nativeHandle == 0L) {
            showErrorView("adon startup error:\n${initError ?: "unknown native error"}")
            return
        }

        val view = AdonSurfaceView(this, nativeHandle) { err ->
            showErrorView("GPU init error:\n$err")
        }
        surfaceView = view
        setContentView(view)

        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    if (nativeHandle != 0L && AdonNative.nativeOnBackPressed(nativeHandle)) {
                        return
                    }
                    isEnabled = false
                    onBackPressedDispatcher.onBackPressed()
                    isEnabled = true
                }
            },
        )
    }

    private fun showErrorView(message: String) {
        val fallback = TextView(this).apply {
            setBackgroundColor(Color.parseColor("#0F172A"))
            setTextColor(Color.parseColor("#F8FAFC"))
            textSize = 15f
            gravity = Gravity.CENTER
            setPadding(48, 48, 48, 48)
            text = message
        }
        setContentView(fallback)
    }

    override fun onPause() {
        super.onPause()
        surfaceView?.onHostPause()
        if (nativeHandle != 0L) {
            AdonNative.nativeOnPause(nativeHandle)
        }
    }

    override fun onResume() {
        super.onResume()
        if (nativeHandle != 0L) {
            AdonNative.nativeOnResume(nativeHandle)
        }
        surfaceView?.onHostResume()
    }

    override fun onDestroy() {
        super.onDestroy()
        if (nativeHandle != 0L) {
            AdonNative.nativeDestroy(nativeHandle)
            nativeHandle = 0L
        }
    }

    private fun stageAssetsIfNeeded(): File {
        val root = File(filesDir, "adon").apply { mkdirs() }
        val manifest = runCatching { assets.open("adon/manifest.json").bufferedReader().readText() }.getOrNull()
        val stampFile = File(root, ".manifest.json")
        if (manifest != null && stampFile.isFile && stampFile.readText() == manifest) {
            return root
        }

        val bundleEntries = assets.list("adon") ?: emptyArray()
        for (name in bundleEntries) {
            val outFile = File(root, name)
            assets.open("adon/$name").use { input ->
                outFile.outputStream().use { output -> input.copyTo(output) }
            }
        }

        val appZip = File(root, "adon_app.zip")
        if (appZip.isFile) {
            unzipInto(appZip, root)
        }
        if (manifest != null) {
            stampFile.writeText(manifest)
        }
        return root
    }

    private fun unzipInto(zipFile: File, targetDir: File) {
        val canonicalTarget = targetDir.canonicalPath + File.separator
        ZipInputStream(zipFile.inputStream().buffered()).use { zis ->
            var entry = zis.nextEntry
            while (entry != null) {
                val out = File(targetDir, entry.name)
                if (!out.canonicalPath.startsWith(canonicalTarget)) {
                    throw SecurityException("Zip path traversal blocked: ${entry.name}")
                }
                if (entry.isDirectory) {
                    out.mkdirs()
                } else {
                    out.parentFile?.mkdirs()
                    out.outputStream().use { zis.copyTo(it) }
                }
                entry = zis.nextEntry
            }
        }
    }

    private fun configurePythonEnv(adonRoot: File) {
        val stdlib = File(adonRoot, "stdlib.zip")
        val pyPath = listOf(
            adonRoot.absolutePath,
            File(adonRoot, "adon_app.zip").absolutePath,
            stdlib.takeIf { it.isFile }?.absolutePath,
        ).filterNotNull().joinToString(File.pathSeparator)

        runCatching {
            Os.setenv("PYTHONHOME", adonRoot.absolutePath, true)
            Os.setenv("PYTHONPATH", pyPath, true)
            Os.setenv("ADON_PYTHON_PATH", adonRoot.absolutePath, true)
        }
    }
}
