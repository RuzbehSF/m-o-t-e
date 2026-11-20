package app.mote.player

import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.Handler
import android.os.Looper
import androidx.core.content.ContextCompat
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import java.util.concurrent.atomic.AtomicBoolean

/** Handles only explicit, app-internal widget actions. */
class MoteWidgetActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action?.takeIf(MoteWidgetManager::isAllowedAction) ?: return
        val appContext = context.applicationContext
        val pendingResult = goAsync()
        val handler = Handler(Looper.getMainLooper())
        val completed = AtomicBoolean(false)
        val future = try {
            val token = SessionToken(appContext, ComponentName(appContext, PlaybackService::class.java))
            MediaController.Builder(appContext, token).buildAsync()
        } catch (_: Exception) {
            pendingResult.finish()
            return
        }
        lateinit var timeout: Runnable

        fun finish() {
            if (!completed.compareAndSet(false, true)) return
            handler.removeCallbacks(timeout)
            MediaController.releaseFuture(future)
            pendingResult.finish()
        }

        timeout = Runnable { finish() }
        handler.postDelayed(timeout, ACTION_TIMEOUT_MS)
        future.addListener({
            try {
                val controller = future.get()
                val service = PlaybackService.instance
                if (service == null) {
                    if (!MoteWidgetManager.handleAction(appContext, controller, action)) {
                        MoteWidgetManager.updateAllWidgets(appContext, controller)
                    }
                    finish()
                } else {
                    service.whenSnapshotRestored { restored ->
                        if (!completed.get()) {
                            try {
                                if (restored && !MoteWidgetManager.handleAction(appContext, controller, action)) {
                                    MoteWidgetManager.updateAllWidgets(appContext, controller)
                                }
                            } finally {
                                finish()
                            }
                        }
                    }
                }
            } catch (_: Exception) {
                finish()
            }
        }, ContextCompat.getMainExecutor(appContext))
    }

    private companion object {
        const val ACTION_TIMEOUT_MS = 10_000L
    }
}
