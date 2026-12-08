package app.folio.document

import android.content.Intent
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

// The file another app asks the Folio to open (specs/09-entrada.md, "Abrir
// com o Folio (Android)"): kept until the page takes it with
// FolioAndroid.takeOpened(). With the Folio already open, the page also hears
// of it by the folio-open event. The page also turns the immersive mode (the
// fullscreen of Design/specs/14-fullscreen.md) on and off by
// FolioAndroid.setImmersive().
class MainActivity : TauriActivity() {
  private var opened: String? = null
  private var webView: WebView? = null

  // Remembered so the mode survives a rotation and a return from another app.
  @Volatile private var immersive = false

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

  override fun onResume() {
    super.onResume()
    applyImmersive()
  }

  override fun onWindowFocusChanged(hasFocus: Boolean) {
    super.onWindowFocusChanged(hasFocus)
    if (hasFocus) applyImmersive()
  }

  // Hides or shows both system bars; a swipe from the edge brings them over
  // the content for a moment, without pushing it.
  private fun applyImmersive() {
    val controller = WindowInsetsControllerCompat(window, window.decorView)
    controller.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
    if (immersive) controller.hide(WindowInsetsCompat.Type.systemBars())
    else controller.show(WindowInsetsCompat.Type.systemBars())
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

    // Called from the page's thread; the bars change on the UI thread.
    @JavascriptInterface
    fun setImmersive(on: Boolean) {
      immersive = on
      runOnUiThread { applyImmersive() }
    }
  }
}
