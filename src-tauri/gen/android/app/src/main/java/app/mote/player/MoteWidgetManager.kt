package app.mote.player

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.util.LruCache
import android.view.View
import android.widget.RemoteViews
import androidx.core.content.ContextCompat
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.google.common.util.concurrent.ListenableFuture
import java.util.LinkedHashMap
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

object MoteWidgetManager {
    const val ACTION_PLAY_PAUSE = "app.mote.player.WIDGET_PLAY_PAUSE"
    const val ACTION_NEXT = "app.mote.player.WIDGET_NEXT"
    const val ACTION_PREV = "app.mote.player.WIDGET_PREV"
    const val ACTION_SHUFFLE = "app.mote.player.WIDGET_SHUFFLE"

    private data class WidgetState(
        val hasTrack: Boolean,
        val isPlaying: Boolean,
        val title: String?,
        val artist: String?,
        val uri: String?,
        val shuffleEnabled: Boolean,
    )

    private data class WidgetPalette(
        val primary: Int,
        val secondary: Int,
        val accent: Int,
        val playIcon: Int,
    )

    private val allowedActions = setOf(ACTION_PLAY_PAUSE, ACTION_NEXT, ACTION_PREV, ACTION_SHUFFLE)
    private val mainHandler = Handler(Looper.getMainLooper())
    private val artworkExecutor = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "mote-widget-artwork").apply { isDaemon = true }
    }
    private val artworkCache = object : LruCache<String, Bitmap>(4 * 1024 * 1024) {
        override fun sizeOf(key: String, value: Bitmap): Int = value.byteCount
    }
    private val pendingArtwork = ConcurrentHashMap.newKeySet<String>()
    private val missingArtwork = object : LinkedHashMap<String, Unit>(16, 0.75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, Unit>?): Boolean = size > 64
    }
    private val refreshLock = Any()
    private var refreshFuture: ListenableFuture<MediaController>? = null

    @Volatile
    private var latestState = WidgetState(false, false, null, null, null, false)

    fun isAllowedAction(action: String?): Boolean = action != null && action in allowedActions

    /** Reconnects to the media session when Android asks a widget to render after process death. */
    fun refreshWidgets(
        context: Context,
        requestedWidgetIds: IntArray? = null,
        requestedProvider: Class<out AppWidgetProvider>? = null,
    ) {
        val appContext = context.applicationContext
        val manager = AppWidgetManager.getInstance(appContext)
        val hasRequestedWidgets = requestedWidgetIds?.isNotEmpty() == true
        val hasRegisteredWidgets = when (requestedProvider) {
            MoteCompactWidget::class.java -> manager.getAppWidgetIds(ComponentName(appContext, MoteCompactWidget::class.java)).isNotEmpty()
            MoteWideWidget::class.java -> manager.getAppWidgetIds(ComponentName(appContext, MoteWideWidget::class.java)).isNotEmpty()
            else -> manager.getAppWidgetIds(ComponentName(appContext, MoteCompactWidget::class.java)).isNotEmpty() ||
                manager.getAppWidgetIds(ComponentName(appContext, MoteWideWidget::class.java)).isNotEmpty()
        }
        val hasWidgets = hasRequestedWidgets || hasRegisteredWidgets
        if (!hasWidgets) return

        val service = PlaybackService.instance
        if (service != null) {
            service.whenSnapshotRestored { restored ->
                updateAllWidgets(appContext, if (restored) service.activePlayer else null, requestedWidgetIds, requestedProvider)
            }
            return
        }

        // Render a valid idle state immediately before awaiting MediaController connection.
        updateAllWidgets(appContext, null, requestedWidgetIds, requestedProvider)

        synchronized(refreshLock) {
            if (refreshFuture != null) return
            val token = SessionToken(appContext, ComponentName(appContext, PlaybackService::class.java))
            val future = MediaController.Builder(appContext, token).buildAsync()
            refreshFuture = future
            val completed = AtomicBoolean(false)

            fun finish(controller: MediaController?) {
                if (!completed.compareAndSet(false, true)) return
                mainHandler.post {
                    if (controller != null) {
                        updateAllWidgets(appContext, controller, requestedWidgetIds, requestedProvider)
                    }
                    synchronized(refreshLock) {
                        if (refreshFuture === future) refreshFuture = null
                    }
                    MediaController.releaseFuture(future)
                }
            }

            future.addListener({
                try {
                    val controller = future.get()
                    val connectedService = PlaybackService.instance
                    if (connectedService == null) finish(controller)
                    else connectedService.whenSnapshotRestored { restored -> finish(if (restored) controller else null) }
                } catch (_: Exception) {
                    finish(null)
                }
            }, ContextCompat.getMainExecutor(appContext))
        }
    }

    fun updateAllWidgets(
        context: Context,
        player: Player?,
        requestedWidgetIds: IntArray? = null,
        requestedProvider: Class<out AppWidgetProvider>? = null,
    ) {
        if (Looper.myLooper() != Looper.getMainLooper()) {
            mainHandler.post {
                updateAllWidgets(context.applicationContext, player, requestedWidgetIds, requestedProvider)
            }
            return
        }

        val mediaItem = player?.currentMediaItem
        val metadata = mediaItem?.mediaMetadata
        val uri = mediaItem?.localConfiguration?.uri?.toString()
            ?: mediaItem?.mediaId?.takeIf { it.startsWith("content://") }
        val state = WidgetState(
            hasTrack = mediaItem != null,
            isPlaying = player?.isPlaying ?: false,
            title = metadata?.title?.toString()?.takeIf { it.isNotBlank() },
            artist = metadata?.artist?.toString()?.takeIf { it.isNotBlank() },
            uri = uri,
            shuffleEnabled = player?.shuffleModeEnabled ?: false,
        )
        // Skip the RemoteViews rebuild entirely when nothing the widget displays has
        // actually changed — PlaybackService calls this on every playback callback
        // (position discontinuities, timeline changes, etc.), so without this guard
        // identical state triggers a full re-render + AppWidgetManager IPC each time.
        if (state == latestState && requestedWidgetIds == null && requestedProvider == null) return
        latestState = state
        renderWidgets(
            context.applicationContext,
            state,
            state.uri?.let(artworkCache::get),
            requestedWidgetIds,
            requestedProvider,
        )
        state.uri?.let { requestArtwork(context.applicationContext, it) }
    }

    fun handleAction(context: Context, player: Player, action: String?): Boolean {
        if (!isAllowedAction(action)) return false
        if (!player.isCommandAvailable(Player.COMMAND_PLAY_PAUSE) && action == ACTION_PLAY_PAUSE) return false

        when (action) {
            ACTION_PLAY_PAUSE -> {
                if (player.playbackState == Player.STATE_ENDED) {
                    if (!player.isCommandAvailable(Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM)) return false
                    player.seekTo(0)
                    player.play()
                } else if (player.playWhenReady) {
                    player.pause()
                } else {
                    player.play()
                }
            }
            ACTION_NEXT -> {
                if (player.currentMediaItem != null && player.repeatMode == Player.REPEAT_MODE_ONE) {
                    if (!player.isCommandAvailable(Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM)) return false
                    player.seekTo(0L)
                } else {
                    if (!player.isCommandAvailable(Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM) || !player.hasNextMediaItem()) return false
                    player.seekToNextMediaItem()
                }
            }
            ACTION_PREV -> {
                if (player.currentMediaItem != null && player.currentPosition > 3_000L) {
                    if (!player.isCommandAvailable(Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM)) return false
                    player.seekTo(0L)
                } else {
                    if (!player.isCommandAvailable(Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM) || !player.hasPreviousMediaItem()) return false
                    player.seekToPreviousMediaItem()
                }
            }
            ACTION_SHUFFLE -> {
                if (!player.isCommandAvailable(Player.COMMAND_SET_SHUFFLE_MODE)) return false
                player.shuffleModeEnabled = !player.shuffleModeEnabled
            }
        }

        updateAllWidgets(context, player)
        return true
    }

    private fun renderWidgets(
        context: Context,
        state: WidgetState,
        artwork: Bitmap?,
        requestedWidgetIds: IntArray? = null,
        requestedProvider: Class<out AppWidgetProvider>? = null,
    ) {
        val appWidgetManager = AppWidgetManager.getInstance(context)
        val compactIds = when (requestedProvider) {
            MoteCompactWidget::class.java -> requestedWidgetIds
                ?: appWidgetManager.getAppWidgetIds(ComponentName(context, MoteCompactWidget::class.java))
            MoteWideWidget::class.java -> intArrayOf()
            else -> appWidgetManager.getAppWidgetIds(ComponentName(context, MoteCompactWidget::class.java))
        }
        val wideIds = when (requestedProvider) {
            MoteWideWidget::class.java -> requestedWidgetIds
                ?: appWidgetManager.getAppWidgetIds(ComponentName(context, MoteWideWidget::class.java))
            MoteCompactWidget::class.java -> intArrayOf()
            else -> appWidgetManager.getAppWidgetIds(ComponentName(context, MoteWideWidget::class.java))
        }

        if (compactIds.isNotEmpty()) {
            appWidgetManager.updateAppWidget(compactIds, buildCompactViews(context, state, artwork))
        }
        if (wideIds.isNotEmpty()) {
            appWidgetManager.updateAppWidget(wideIds, buildWideViews(context, state, artwork))
        }
    }

    private fun buildCompactViews(context: Context, state: WidgetState, artwork: Bitmap?): RemoteViews {
        val views = RemoteViews(context.packageName, R.layout.widget_compact_2x2)
        val palette = palette(context)
        views.setInt(R.id.widget_compact_root, "setBackgroundResource", R.drawable.widget_background_compact)
        views.setInt(R.id.widget_glass_rim, "setBackgroundResource", R.drawable.widget_glass_rim)
        views.setInt(R.id.widget_play_pause, "setBackgroundResource", R.drawable.widget_button_ivory)
        views.setTextColor(R.id.widget_title, palette.primary)
        views.setTextColor(R.id.widget_artist, palette.secondary)
        views.setTextColor(R.id.widget_idle_title, palette.secondary)
        if (!state.hasTrack) {
            views.setViewVisibility(R.id.widget_art, View.GONE)
            views.setViewVisibility(R.id.widget_overlay, View.GONE)
            views.setViewVisibility(R.id.widget_compact_brand, View.GONE)
            views.setViewVisibility(R.id.widget_idle_view, View.VISIBLE)
            views.setViewVisibility(R.id.widget_play_pause, View.GONE)
            views.setTextViewText(R.id.widget_title, "mote")
            views.setTextViewText(R.id.widget_artist, "Tap to open")
        } else {
            views.setViewVisibility(R.id.widget_idle_view, View.GONE)
            views.setViewVisibility(R.id.widget_compact_brand, View.VISIBLE)
            views.setViewVisibility(R.id.widget_play_pause, View.VISIBLE)
            views.setTextViewText(R.id.widget_title, state.title ?: "Selected audio")
            views.setTextViewText(R.id.widget_artist, state.artist ?: "On this device")
            if (artwork != null) {
                views.setViewVisibility(R.id.widget_art, View.VISIBLE)
                views.setViewVisibility(R.id.widget_overlay, View.VISIBLE)
                views.setImageViewBitmap(R.id.widget_art, artwork)
            } else {
                views.setViewVisibility(R.id.widget_art, View.GONE)
                views.setViewVisibility(R.id.widget_overlay, View.GONE)
            }
            views.setImageViewResource(
                R.id.widget_play_pause,
                if (state.isPlaying) R.drawable.ic_widget_pause else R.drawable.ic_widget_play
            )
            views.setContentDescription(
                R.id.widget_play_pause,
                context.getString(if (state.isPlaying) R.string.widget_pause else R.string.widget_play)
            )
            views.setInt(R.id.widget_play_pause, "setColorFilter", palette.playIcon)
        }

        val openAppPendingIntent = openAppPendingIntent(context)
        views.setOnClickPendingIntent(R.id.widget_compact_root, openAppPendingIntent)
        if (state.hasTrack) {
            views.setOnClickPendingIntent(
                R.id.widget_play_pause,
                createActionPendingIntent(context, ACTION_PLAY_PAUSE, 101)
            )
        }
        return views
    }

    private fun buildWideViews(context: Context, state: WidgetState, artwork: Bitmap?): RemoteViews {
        val views = RemoteViews(context.packageName, R.layout.widget_wide_4x2)
        val palette = palette(context)
        views.setInt(R.id.widget_wide_root, "setBackgroundResource", R.drawable.widget_background_wide)
        views.setInt(R.id.widget_art, "setBackgroundResource", R.drawable.widget_art_rounded)
        views.setInt(R.id.widget_controls, "setBackgroundResource", R.drawable.widget_glass_deck)
        views.setInt(R.id.widget_idle_pill, "setBackgroundResource", R.drawable.widget_glass_deck)
        views.setInt(R.id.widget_shuffle, "setBackgroundResource", R.drawable.widget_button_glass)
        views.setInt(R.id.widget_prev, "setBackgroundResource", R.drawable.widget_button_glass)
        views.setInt(R.id.widget_next, "setBackgroundResource", R.drawable.widget_button_glass)
        views.setInt(R.id.widget_play_pause, "setBackgroundResource", R.drawable.widget_button_ivory)
        views.setInt(R.id.widget_prev, "setColorFilter", palette.primary)
        views.setInt(R.id.widget_next, "setColorFilter", palette.primary)
        views.setTextColor(R.id.widget_title, palette.primary)
        views.setTextColor(R.id.widget_artist, palette.secondary)
        views.setTextColor(R.id.widget_idle_pill_text, palette.secondary)
        views.setTextViewText(R.id.widget_title, state.title ?: "mote")
        views.setTextViewText(
            R.id.widget_artist,
            state.artist ?: if (state.hasTrack) "On this device" else "Sound, without noise."
        )

        if (artwork != null) {
            views.setViewVisibility(R.id.widget_art, View.VISIBLE)
            views.setViewVisibility(R.id.widget_art_fallback, View.GONE)
            views.setImageViewBitmap(R.id.widget_art, artwork)
        } else {
            views.setViewVisibility(R.id.widget_art, View.VISIBLE)
            views.setViewVisibility(R.id.widget_art_fallback, View.VISIBLE)
            views.setImageViewResource(R.id.widget_art, R.drawable.widget_art_rounded)
        }

        views.setViewVisibility(R.id.widget_controls, if (state.hasTrack) View.VISIBLE else View.GONE)
        views.setViewVisibility(R.id.widget_idle_pill, if (state.hasTrack) View.GONE else View.VISIBLE)
        views.setImageViewResource(
            R.id.widget_play_pause,
            if (state.isPlaying) R.drawable.ic_widget_pause else R.drawable.ic_widget_play
        )
        views.setContentDescription(
            R.id.widget_play_pause,
            context.getString(if (state.isPlaying) R.string.widget_pause else R.string.widget_play)
        )
        views.setInt(R.id.widget_play_pause, "setColorFilter", palette.playIcon)
        views.setInt(
            R.id.widget_shuffle,
            "setColorFilter",
            if (state.shuffleEnabled) palette.accent else palette.secondary
        )

        val openAppPendingIntent = openAppPendingIntent(context)
        views.setOnClickPendingIntent(R.id.widget_wide_root, openAppPendingIntent)
        views.setOnClickPendingIntent(R.id.widget_art, openAppPendingIntent)
        views.setOnClickPendingIntent(R.id.widget_title, openAppPendingIntent)
        views.setOnClickPendingIntent(R.id.widget_idle_pill, openAppPendingIntent)
        if (state.hasTrack) {
            views.setOnClickPendingIntent(R.id.widget_play_pause, createActionPendingIntent(context, ACTION_PLAY_PAUSE, 201))
            views.setOnClickPendingIntent(R.id.widget_next, createActionPendingIntent(context, ACTION_NEXT, 202))
            views.setOnClickPendingIntent(R.id.widget_prev, createActionPendingIntent(context, ACTION_PREV, 203))
            views.setOnClickPendingIntent(R.id.widget_shuffle, createActionPendingIntent(context, ACTION_SHUFFLE, 204))
        }
        return views
    }

    private fun palette(context: Context): WidgetPalette = WidgetPalette(
        primary = context.getColor(R.color.mote_text_primary),
        secondary = context.getColor(R.color.mote_text_secondary),
        accent = context.getColor(R.color.mote_accent),
        playIcon = context.getColor(R.color.mote_bg),
    )

    private fun openAppPendingIntent(context: Context): PendingIntent {
        val intent = Intent(context, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP
        }
        return PendingIntent.getActivity(
            context, 100, intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private fun createActionPendingIntent(context: Context, action: String, requestCode: Int): PendingIntent {
        val intent = Intent(context, MoteWidgetActionReceiver::class.java).apply { this.action = action }
        return PendingIntent.getBroadcast(
            context, requestCode, intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private fun requestArtwork(context: Context, uriString: String) {
        if (!uriString.startsWith("content://") || artworkCache.get(uriString) != null) return
        synchronized(missingArtwork) {
            if (uriString in missingArtwork) return
        }
        if (!pendingArtwork.add(uriString)) return

        artworkExecutor.execute {
            val bitmap = loadArtwork(context, uriString)
            if (bitmap == null) {
                synchronized(missingArtwork) { missingArtwork[uriString] = Unit }
            } else {
                artworkCache.put(uriString, bitmap)
            }
            pendingArtwork.remove(uriString)
            mainHandler.post {
                val current = latestState
                if (current.uri == uriString) renderWidgets(context, current, bitmap)
            }
        }
    }

    private fun loadArtwork(context: Context, uriString: String): Bitmap? {
        val retriever = MediaMetadataRetriever()
        return try {
            retriever.setDataSource(context, Uri.parse(uriString))
            val pictureBytes = retriever.embeddedPicture ?: return null
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeByteArray(pictureBytes, 0, pictureBytes.size, bounds)
            if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null

            val targetPixels = (160 * context.resources.displayMetrics.density).toInt().coerceAtLeast(160)
            val longestSide = maxOf(bounds.outWidth, bounds.outHeight)
            var sampleSize = 1
            while (longestSide / (sampleSize * 2) >= targetPixels) sampleSize *= 2

            BitmapFactory.decodeByteArray(
                pictureBytes,
                0,
                pictureBytes.size,
                BitmapFactory.Options().apply {
                    inSampleSize = sampleSize
                    inPreferredConfig = Bitmap.Config.RGB_565
                }
            )
        } catch (_: Exception) {
            null
        } finally {
            try { retriever.release() } catch (_: Exception) { }
        }
    }
}
