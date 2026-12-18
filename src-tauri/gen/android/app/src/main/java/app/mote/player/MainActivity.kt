package app.mote.player

import android.app.Activity
import android.content.IntentSender
import android.os.Bundle
import android.os.Looper
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.IntentSenderRequest
import androidx.activity.result.contract.ActivityResultContracts

class MainActivity : TauriActivity() {
  private var pendingIntentSenderCallback: ((Boolean) -> Unit)? = null

  private val intentSenderLauncher: ActivityResultLauncher<IntentSenderRequest> =
    registerForActivityResult(ActivityResultContracts.StartIntentSenderForResult()) { result ->
      val callback = pendingIntentSenderCallback
      pendingIntentSenderCallback = null
      callback?.invoke(result.resultCode == Activity.RESULT_OK)
    }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        moveTaskToBack(true)
      }
    })
  }

  fun launchIntentSenderForResult(intentSender: IntentSender, onComplete: (Boolean) -> Unit) {
    val launch = Runnable {
      if (isFinishing || isDestroyed || pendingIntentSenderCallback != null) {
        onComplete(false)
        return@Runnable
      }
      pendingIntentSenderCallback = onComplete
      try {
        intentSenderLauncher.launch(IntentSenderRequest.Builder(intentSender).build())
      } catch (_: Exception) {
        pendingIntentSenderCallback = null
        onComplete(false)
      }
    }
    if (Looper.myLooper() == Looper.getMainLooper()) {
      launch.run()
    } else {
      runOnUiThread(launch)
    }
  }
}
