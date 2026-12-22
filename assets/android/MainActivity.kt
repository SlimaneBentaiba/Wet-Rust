package dev.dioxus.main

import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView

class MainActivity : WryActivity() {
    private val ui = Handler(Looper.getMainLooper())

    // Once the app is on screen, the window can be plain black.
    private val toBlack = Runnable {
        window.setBackgroundDrawable(ColorDrawable(Color.BLACK))
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Keep the launch theme (black + Wet logo) as the window background
        // until the app has drawn its first screen. Switching to a plain
        // black window here is what caused the empty black screen.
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
        // Safety net: never keep the logo background forever.
        ui.postDelayed(toBlack, 4000)
    }

    override fun onWebViewCreate(webView: WebView) {
        // Black WebView background before the HTML is drawn.
        webView.setBackgroundColor(Color.BLACK)
        // No scroll bars (the white bar on the right side).
        webView.isVerticalScrollBarEnabled = false
        webView.isHorizontalScrollBarEnabled = false
        webView.overScrollMode = View.OVER_SCROLL_NEVER
        // The page calls WetNative.ready() after its first screen is drawn.
        webView.addJavascriptInterface(WetBridge(), "WetNative")
    }

    inner class WetBridge {
        @JavascriptInterface
        fun ready() {
            ui.post(toBlack)
        }
    }
}
