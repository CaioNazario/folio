package com.caionazario.folio

import android.content.Intent
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

// The file another app asks the Folio to open (specs/09-entrada.md, "Abrir
// com o Folio (Android)"): kept until the page takes it with
// FolioAndroid.takeOpened(). With the Folio already open, the page also hears
// of it by the folio-open event.
class MainActivity : TauriActivity() {
  private var opened: String? = null
  private var webView: WebView? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    // A restored activity already handed its file over.
    if (savedInstanceState == null) keep(viewedUri(intent))
    super.onCreate(savedInstanceState)
  }

  override fun onWebViewCreate(webView: WebView) {
    this.webView = webView
    webView.addJavascriptInterface(OpenedBridge(), "FolioAndroid")
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    val uri = viewedUri(intent) ?: return
    keep(uri)
    webView?.post { webView?.evaluateJavascript("window.dispatchEvent(new Event('folio-open'))", null) }
  }

  private fun viewedUri(intent: Intent?): String? =
    if (intent?.action == Intent.ACTION_VIEW) intent.data?.toString() else null

  @Synchronized
  private fun keep(uri: String?) {
    opened = uri
  }

  @Synchronized
  private fun take(): String? = opened.also { opened = null }

  // The page calls it from its own thread, hence the synchronized access.
  inner class OpenedBridge {
    @JavascriptInterface
    fun takeOpened(): String? = take()
  }
}
