package app.folio.document

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.Settings
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

// "All files access" for the public Documents/Folio (specs/03-workspace.md,
// "Workspace no Android"). Only the Rust side calls it: the page never tells
// the Rust whether access was granted, nor where Documents is.
@TauriPlugin
class FolioPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun storageAccess(invoke: Invoke) {
    invoke.resolve(state())
  }

  @Command
  fun requestStorageAccess(invoke: Invoke) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
      invoke.resolve(state())
      return
    }
    val intent = Intent(
      Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,
      Uri.parse("package:${activity.packageName}"),
    )
    startActivityForResult(invoke, intent, "storageAccessResult")
  }

  // The settings screen gives no useful result code: the state is read again.
  @ActivityCallback
  fun storageAccessResult(invoke: Invoke, result: ActivityResult) {
    invoke.resolve(state())
  }

  // Android 7 to 10 have no such permission: the Folio stays private there.
  private fun state(): JSObject {
    val state = JSObject()
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
      state.put("access", "Unsupported")
      return state
    }
    if (!Environment.isExternalStorageManager()) {
      state.put("access", "Denied")
      return state
    }
    val documents = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOCUMENTS)
    state.put("access", "Granted")
    state.put("documents", documents.absolutePath)
    return state
  }
}
