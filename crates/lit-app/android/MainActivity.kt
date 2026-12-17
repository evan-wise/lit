package dev.dioxus.main

import android.os.Build
import android.os.Bundle
import android.view.WindowManager.LayoutParams
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

typealias BuildConfig = app.lit.reading.BuildConfig

class MainActivity : WryActivity() {
    /** Draws behind the camera, which Android would otherwise cover with a black bar. */
    override fun onCreate(savedInstanceState: Bundle?) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            window.attributes = window.attributes.apply {
                layoutInDisplayCutoutMode = LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            }
        }
        WindowCompat.setDecorFitsSystemWindows(window, false)
        super.onCreate(savedInstanceState)

        // Android no longer makes room for the keyboard itself, so do it here.
        // The camera's inset goes on to the page, which keeps its buttons clear.
        val keyboard = WindowInsetsCompat.Type.ime()
        ViewCompat.setOnApplyWindowInsetsListener(findViewById(android.R.id.content)) { view, insets ->
            view.setPadding(0, 0, 0, insets.getInsets(keyboard).bottom)
            WindowInsetsCompat.Builder(insets).setInsets(keyboard, Insets.NONE).build()
        }
    }

    /** Fills the screen, so that small hands do not leave the app by accident. */
    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus) return
        WindowCompat.getInsetsController(window, window.decorView).apply {
            systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            hide(WindowInsetsCompat.Type.systemBars())
        }
    }
}
