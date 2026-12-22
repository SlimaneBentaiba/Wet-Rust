package dev.dioxus.main

import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.os.Build
import android.os.Bundle
import android.view.View
import android.webkit.WebView
import com.slimane.wet.R

class MainActivity : WryActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        // Switch from the splash theme to the plain black app theme.
        setTheme(R.style.AppTheme)
        // Paint the window black before the first frame, so no white flash.
        window.setBackgroundDrawable(ColorDrawable(Color.BLACK))
        window.statusBarColor = Color.BLACK
        window.navigationBarColor = Color.BLACK
        // Keep the status and navigation bar icons light on the black bars.
        var flags = window.decorView.systemUiVisibility
        flags = flags and View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR.inv()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            flags = flags and View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR.inv()
        }
        window.decorView.systemUiVisibility = flags
        super.onCreate(savedInstanceState)
    }

    override fun onWebViewCreate(webView: WebView) {
        // Black WebView background before the HTML is drawn.
        webView.setBackgroundColor(Color.BLACK)
    }
}
