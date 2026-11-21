package app.mote.player

import android.app.PendingIntent
import android.content.Intent
import android.os.Handler
import android.os.Looper
import android.media.audiofx.Equalizer
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.ForwardingPlayer
import androidx.media3.common.MediaItem
import androidx.media3.common.Player
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import java.util.Calendar
import java.util.UUID

internal object SleepTimerManager {
    private val handler = Handler(Looper.getMainLooper())
    var active = false
        private set
    var endOfTrack = false
        private set
    var triggerTimeMs = 0L
        private set

    private val timerRunnable = Runnable {
        active = false
        endOfTrack = false
        triggerTimeMs = 0L
        PlaybackService.instance?.pausePlayer()
    }

    fun startTimer(minutes: Int) {
        cancel()
        val durationMs = minutes * 60 * 1000L
        triggerTimeMs = System.currentTimeMillis() + durationMs
        endOfTrack = false
        active = true
        handler.postDelayed(timerRunnable, durationMs)
    }

    fun startEndOfTrack() {
        cancel()
        endOfTrack = true
        active = true
        triggerTimeMs = 0L
    }

    fun cancel() {
        handler.removeCallbacks(timerRunnable)
        active = false
        endOfTrack = false
        triggerTimeMs = 0L
    }

    fun onTrackTransition() {
        if (active && endOfTrack) {
            cancel()
            PlaybackService.instance?.pausePlayer()
        }
    }

    val remainingMs: Long
        get() = if (active && !endOfTrack) maxOf(0L, triggerTimeMs - System.currentTimeMillis()) else 0L
}

class PlaybackService : MediaSessionService() {
    private var session: MediaSession? = null
    private var player: ExoPlayer? = null
    private var snapshots: PlaybackSnapshotStore? = null
    private var destroyed = false
    private var equalizerEnabled = false
    private var equalizerGainsDb = FloatArray(5)
    private var equalizer: Equalizer? = null
    private var equalizerSessionId = 0
    private val snapshotHandler = Handler(Looper.getMainLooper())
    private val snapshotReadyCallbacks = mutableListOf<(Boolean) -> Unit>()
    private var snapshotRestoreComplete = false
    private val checkpoint = Runnable { persistAndScheduleNext() }
    private var historyTrackUri: String? = null
    private var historyTrackId: Long? = null
    private var historySessionId: String? = null
    private var historySessionStartedAt: Long = 0L
    private var historySessionLocalHour: Int = 12
    private var historyTrackDurationMs: Long = 0L
    private var historyAccumulatedMs = 0L
    private var historyLastPositionMs: Long? = null
    private var historyCounted = false
    private val historySample = Runnable { sampleListeningProgress() }
    private val playerListener = object : Player.Listener {
        override fun onTimelineChanged(timeline: androidx.media3.common.Timeline, reason: Int) {
            scheduleCheckpoint()
            refreshHistoryTrackDuration(player)
            MoteWidgetManager.updateAllWidgets(applicationContext, player)
        }
        override fun onMediaItemTransition(mediaItem: MediaItem?, reason: Int) {
            scheduleCheckpoint()
            val current = player ?: return
            finalizeCurrentSession(reason)
            beginListeningTrack(mediaItem)
            if (reason == Player.MEDIA_ITEM_TRANSITION_REASON_AUTO) {
                SleepTimerManager.onTrackTransition()
            }
            MoteWidgetManager.updateAllWidgets(applicationContext, current)
        }
        override fun onPositionDiscontinuity(oldPosition: Player.PositionInfo, newPosition: Player.PositionInfo, reason: Int) {
            scheduleCheckpoint()
            if (oldPosition.positionMs >= 0L && oldPosition.mediaItem?.localConfiguration?.uri?.toString() == historyTrackUri) {
                accumulateListeningProgress(oldPosition.positionMs)
            }
            val current = player
            historyLastPositionMs = if (current?.isPlaying == true) current.currentPosition.coerceAtLeast(0L) else null
        }
        override fun onRepeatModeChanged(repeatMode: Int) = scheduleCheckpoint()
        override fun onShuffleModeEnabledChanged(shuffleModeEnabled: Boolean) {
            scheduleCheckpoint()
            MoteWidgetManager.updateAllWidgets(applicationContext, player)
        }
        override fun onIsPlayingChanged(isPlaying: Boolean) {
            scheduleCheckpoint()
            val current = player
            if (isPlaying) {
                val mediaItem = current?.currentMediaItem
                val uri = mediaItem?.localConfiguration?.uri?.toString()
                if (uri != historyTrackUri) {
                    finalizeCurrentSession(Player.MEDIA_ITEM_TRANSITION_REASON_PLAYLIST_CHANGED)
                    beginListeningTrack(mediaItem)
                } else if (historyAccumulatedMs == 0L && historySessionId != null) {
                    historySessionStartedAt = System.currentTimeMillis()
                    historySessionLocalHour = Calendar.getInstance().get(Calendar.HOUR_OF_DAY)
                }
                refreshHistoryTrackDuration(current)
                historyLastPositionMs = current?.currentPosition?.coerceAtLeast(0L)
                scheduleHistorySample()
            } else {
                if (current != null && current.currentMediaItem?.localConfiguration?.uri?.toString() == historyTrackUri) {
                    accumulateListeningProgress(current.currentPosition)
                }
                snapshotHandler.removeCallbacks(historySample)
                historyLastPositionMs = null
            }
            MoteWidgetManager.updateAllWidgets(applicationContext, player)
        }
        override fun onAudioSessionIdChanged(audioSessionId: Int) { applyEqualizer() }
        override fun onPlaybackStateChanged(playbackState: Int) {
            scheduleCheckpoint()
            if (playbackState == Player.STATE_READY) {
                applyEqualizer()
                refreshHistoryTrackDuration(player)
            }
            if (playbackState == Player.STATE_ENDED) {
                val current = player
                if (current != null && current.currentMediaItem?.localConfiguration?.uri?.toString() == historyTrackUri) {
                    refreshHistoryTrackDuration(current)
                    accumulateListeningProgress(current.currentPosition)
                }
                recordCurrentSession(completed = true, skipped = false)
                clearListeningTrack()
                SleepTimerManager.onTrackTransition()
            }
            MoteWidgetManager.updateAllWidgets(applicationContext, player)
        }
    }

    override fun onCreate() {
        super.onCreate()
        instance = this
        destroyed = false
        snapshots = PlaybackSnapshotStore(this)
        val equalizerPreferences = getSharedPreferences("mote-audio-lab", MODE_PRIVATE)
        equalizerEnabled = equalizerPreferences.getBoolean("enabled", false)
        equalizerPreferences.getString("bands-db", null)?.split(",")?.mapNotNull { it.toFloatOrNull() }?.takeIf { it.size == 5 }?.let {
            equalizerGainsDb = it.toFloatArray()
        }
        val playbackPlayer = ExoPlayer.Builder(this).build().apply {
            setAudioAttributes(AudioAttributes.Builder().setUsage(C.USAGE_MEDIA).setContentType(C.AUDIO_CONTENT_TYPE_MUSIC).build(), true)
            setHandleAudioBecomingNoisy(true)
        }
        player = playbackPlayer
        playbackPlayer.addListener(playerListener)
        val launchIntent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        val sessionActivity = PendingIntent.getActivity(
            this,
            0,
            launchIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        session = MediaSession.Builder(this, RepeatAwareSessionPlayer(playbackPlayer))
            .setSessionActivity(sessionActivity)
            .build()
        snapshots?.loadAsync { saved ->
            snapshotHandler.post {
                if (destroyed || player !== playbackPlayer) return@post
                try {
                    if (playbackPlayer.mediaItemCount == 0 && saved != null) {
                        playbackPlayer.repeatMode = saved.repeatMode
                        playbackPlayer.shuffleModeEnabled = saved.shuffleEnabled
                        playbackPlayer.setMediaItems(saved.items, saved.currentIndex, saved.positionMs)
                        playbackPlayer.prepare()
                        playbackPlayer.pause()
                    }
                } catch (_: Exception) {
                    // Keep the service available even if a stored queue cannot be restored.
                } finally {
                    completeSnapshotRestore()
                }
            }
        }
    }

    /** Widget controls wait for the persisted queue to finish restoring before acting. */
    fun whenSnapshotRestored(callback: (Boolean) -> Unit) {
        val deliver = Runnable {
            if (destroyed) {
                callback(false)
            } else if (snapshotRestoreComplete) {
                callback(true)
            } else {
                snapshotReadyCallbacks.add(callback)
            }
        }
        if (Looper.myLooper() == Looper.getMainLooper()) deliver.run() else snapshotHandler.post(deliver)
    }

    private fun completeSnapshotRestore() {
        snapshotRestoreComplete = true
        val callbacks = snapshotReadyCallbacks.toList()
        snapshotReadyCallbacks.clear()
        callbacks.forEach { callback ->
            try { callback(true) } catch (_: Exception) { }
        }
        MoteWidgetManager.updateAllWidgets(applicationContext, player)
    }

    fun pausePlayer() {
        player?.pause()
    }

    fun persistSnapshotThen(onPersisted: (Boolean) -> Unit) {
        val current = player
        val store = snapshots
        if (destroyed || !snapshotRestoreComplete || current == null || store == null) {
            onPersisted(false)
            return
        }
        store.save(current, onPersisted)
    }

    val activePlayer: Player?
        get() = player

    val isSnapshotRestoreComplete: Boolean
        get() = snapshotRestoreComplete && !destroyed

    fun updateEqualizer(enabled: Boolean, gainsDb: FloatArray): Boolean {
        if (gainsDb.size != 5 || gainsDb.any { !it.isFinite() || it < -12f || it > 12f }) return false
        val previousEnabled = equalizerEnabled
        val previousGains = equalizerGainsDb
        equalizerEnabled = enabled
        equalizerGainsDb = gainsDb.copyOf()
        if (!applyEqualizer()) {
            equalizerEnabled = previousEnabled
            equalizerGainsDb = previousGains
            applyEqualizer()
            return false
        }
        return true
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = session

    override fun onTaskRemoved(rootIntent: Intent?) {
        val current = player
        if (current == null || (!current.isPlaying && !current.playWhenReady)) {
            stopSelf()
        }
    }

    override fun onDestroy() {
        destroyed = true
        if (instance === this) instance = null
        SleepTimerManager.cancel()
        snapshotHandler.removeCallbacksAndMessages(null)
        snapshotHandler.removeCallbacks(historySample)
        snapshotReadyCallbacks.toList().also { snapshotReadyCallbacks.clear() }.forEach { callback ->
            try { callback(false) } catch (_: Exception) { }
        }
        player?.let { current ->
            if (current.isPlaying && current.currentMediaItem?.localConfiguration?.uri?.toString() == historyTrackUri) {
                refreshHistoryTrackDuration(current)
                accumulateListeningProgress(current.currentPosition)
            }
            val dur = historyTrackDurationMs
            val completed = dur > 0L && historyAccumulatedMs >= (dur * 0.85).toLong()
            recordCurrentSession(completed = completed, skipped = false)
            clearListeningTrack()
            current.removeListener(playerListener)
            snapshots?.save(current)
            session?.release()
            current.release()
        }
        releaseEqualizer()
        session = null
        player = null
        snapshots?.close()
        snapshots = null
        super.onDestroy()
    }

    private fun scheduleCheckpoint() {
        snapshotHandler.removeCallbacks(checkpoint)
        snapshotHandler.postDelayed(checkpoint, CHECKPOINT_DELAY_MS)
    }

    private fun persistAndScheduleNext() {
        val current = player ?: return
        snapshots?.save(current)
        if (current.isPlaying) snapshotHandler.postDelayed(checkpoint, PLAYBACK_CHECKPOINT_INTERVAL_MS)
    }

    private fun beginListeningTrack(mediaItem: MediaItem?) {
        val uri = mediaItem?.localConfiguration?.uri?.toString()
        if (uri == null) {
            clearListeningTrack()
            return
        }
        val current = player
        val extras = mediaItem.mediaMetadata.extras
        historyTrackUri = uri
        historyTrackId = extras?.takeIf { it.containsKey(EXTRA_TRACK_ID) }?.getLong(EXTRA_TRACK_ID)
        historySessionId = UUID.randomUUID().toString()
        historySessionStartedAt = System.currentTimeMillis()
        historySessionLocalHour = Calendar.getInstance().get(Calendar.HOUR_OF_DAY)
        historyTrackDurationMs = 0L
        refreshHistoryTrackDuration(current)
        historyAccumulatedMs = 0L
        historyLastPositionMs = if (current?.isPlaying == true) current.currentPosition.coerceAtLeast(0L) else null
        historyCounted = false
        snapshotHandler.removeCallbacks(historySample)
        scheduleHistorySample()
    }

    private fun clearListeningTrack() {
        historyTrackUri = null
        historyTrackId = null
        historySessionId = null
        historySessionStartedAt = 0L
        historyTrackDurationMs = 0L
        historyAccumulatedMs = 0L
        historyLastPositionMs = null
        historyCounted = false
        snapshotHandler.removeCallbacks(historySample)
    }

    private fun refreshHistoryTrackDuration(current: Player? = player) {
        val active = current ?: return
        val activeUri = active.currentMediaItem?.localConfiguration?.uri?.toString()
        if (activeUri != null && activeUri == historyTrackUri) {
            val durationMs = active.duration
            if (durationMs > 0L && durationMs != C.TIME_UNSET) {
                historyTrackDurationMs = durationMs
            }
        }
    }

    private fun accumulateListeningProgress(positionMs: Long) {
        val clamped = positionMs.coerceAtLeast(0L)
        historyLastPositionMs?.let { previous ->
            val elapsed = clamped - previous
            if (elapsed in 1..MAX_PROGRESS_SAMPLE_GAP_MS) historyAccumulatedMs += elapsed
        }
        historyLastPositionMs = clamped
    }

    private fun finalizeCurrentSession(reason: Int) {
        val completed: Boolean
        val skipped: Boolean
        if (reason == Player.MEDIA_ITEM_TRANSITION_REASON_AUTO) {
            completed = true
            skipped = false
        } else {
            val dur = historyTrackDurationMs
            completed = dur > 0L && historyAccumulatedMs >= (dur * 0.85).toLong()
            skipped = !completed && dur > 0L
        }
        recordCurrentSession(completed = completed, skipped = skipped)
    }

    private fun recordCurrentSession(completed: Boolean, skipped: Boolean) {
        val uri = historyTrackUri ?: return
        val sessionId = historySessionId ?: return
        if (historyAccumulatedMs < MIN_SESSION_LOG_MS) return
        PlaybackHistoryJournal.appendSession(
            context = applicationContext,
            uri = uri,
            trackId = historyTrackId,
            startedAt = historySessionStartedAt,
            durationMs = historyAccumulatedMs,
            completed = completed,
            skipped = skipped,
            localHour = historySessionLocalHour,
            sessionId = sessionId,
        )
    }

    private fun scheduleHistorySample() {
        snapshotHandler.removeCallbacks(historySample)
        if (player?.isPlaying == true) snapshotHandler.postDelayed(historySample, HISTORY_SAMPLE_INTERVAL_MS)
    }

    private fun sampleListeningProgress() {
        val current = player ?: return
        if (!current.isPlaying) {
            historyLastPositionMs = null
            return
        }
        val mediaItem = current.currentMediaItem
        val uri = mediaItem?.localConfiguration?.uri?.toString()
        if (uri != historyTrackUri) {
            finalizeCurrentSession(Player.MEDIA_ITEM_TRANSITION_REASON_PLAYLIST_CHANGED)
            beginListeningTrack(mediaItem)
            historyLastPositionMs = current.currentPosition.coerceAtLeast(0L)
            return
        }

        refreshHistoryTrackDuration(current)
        accumulateListeningProgress(current.currentPosition)

        if (!historyCounted) {
            val durationMs = historyTrackDurationMs.takeIf { it > 0L }
            val thresholdMs = durationMs?.let { minOf(MEANINGFUL_PLAY_MS, (it + 1) / 2) } ?: MEANINGFUL_PLAY_MS
            if (historyAccumulatedMs >= thresholdMs) {
                uri?.let { PlaybackHistoryJournal.append(applicationContext, it) }
                historyCounted = true
            }
        }
        scheduleHistorySample()
    }

    private fun applyEqualizer(): Boolean {
        if (!equalizerEnabled) {
            equalizer?.enabled = false
            releaseEqualizer()
            return true
        }
        val audioSessionId = player?.audioSessionId ?: return true
        if (audioSessionId <= 0) return true
        return try {
            if (equalizer == null || equalizerSessionId != audioSessionId) {
                releaseEqualizer()
                equalizer = Equalizer(0, audioSessionId)
                equalizerSessionId = audioSessionId
            }
            val effect = equalizer ?: return false
            val range = effect.bandLevelRange
            val count = effect.numberOfBands.toInt()
            if (count <= 0) return false
            for (band in 0 until count) {
                val frequencyHz = (effect.getCenterFreq(band.toShort()) / 1000f).coerceAtLeast(1f)
                val gain = interpolateGain(frequencyHz)
                val level = (gain * 100f).toInt().coerceIn(range[0].toInt(), range[1].toInt())
                effect.setBandLevel(band.toShort(), level.toShort())
            }
            effect.enabled = true
            true
        } catch (_: Throwable) {
            releaseEqualizer()
            false
        }
    }

    private fun interpolateGain(frequencyHz: Float): Float {
        val frequencies = floatArrayOf(60f, 250f, 1000f, 4000f, 12000f)
        val logFrequency = kotlin.math.ln(frequencyHz.coerceIn(frequencies.first(), frequencies.last()))
        for (index in 0 until frequencies.lastIndex) {
            val lower = kotlin.math.ln(frequencies[index])
            val upper = kotlin.math.ln(frequencies[index + 1])
            if (logFrequency <= upper) {
                val mix = ((logFrequency - lower) / (upper - lower)).coerceIn(0f, 1f)
                return equalizerGainsDb[index] + (equalizerGainsDb[index + 1] - equalizerGainsDb[index]) * mix
            }
        }
        return equalizerGainsDb.last()
    }

    private fun releaseEqualizer() {
        try { equalizer?.release() } catch (_: Throwable) { }
        equalizer = null
        equalizerSessionId = 0
    }

    companion object {
        var instance: PlaybackService? = null
            private set
        private const val CHECKPOINT_DELAY_MS = 300L
        private const val PLAYBACK_CHECKPOINT_INTERVAL_MS = 15000L
        private const val HISTORY_SAMPLE_INTERVAL_MS = 1000L
        private const val MAX_PROGRESS_SAMPLE_GAP_MS = 2500L
        private const val MEANINGFUL_PLAY_MS = 30000L
        private const val MIN_SESSION_LOG_MS = 2000L
        private const val EXTRA_TRACK_ID = "mote_track_id"
    }
}

/** Keeps Android system/media-button skips consistent with the in-app player controls. */
private class RepeatAwareSessionPlayer(private val delegate: Player) : ForwardingPlayer(delegate) {
    private val repeatOneActive: Boolean
        get() = delegate.currentMediaItem != null && delegate.repeatMode == Player.REPEAT_MODE_ONE

    private val previousRestartsCurrent: Boolean
        get() = delegate.currentMediaItem != null && delegate.currentPosition > 3_000L

    override fun getAvailableCommands(): Player.Commands {
        val commands = super.getAvailableCommands().buildUpon()
        if (repeatOneActive) {
            commands.add(Player.COMMAND_SEEK_TO_NEXT)
            commands.add(Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM)
        }
        if (previousRestartsCurrent) {
            commands.add(Player.COMMAND_SEEK_TO_PREVIOUS)
            commands.add(Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM)
        }
        return commands.build()
    }

    override fun hasNextMediaItem(): Boolean = repeatOneActive || super.hasNextMediaItem()

    override fun hasPreviousMediaItem(): Boolean = previousRestartsCurrent || super.hasPreviousMediaItem()

    override fun isCommandAvailable(command: Int): Boolean {
        if (repeatOneActive && (command == Player.COMMAND_SEEK_TO_NEXT || command == Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM)) return true
        if (previousRestartsCurrent && (command == Player.COMMAND_SEEK_TO_PREVIOUS || command == Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM)) return true
        return super.isCommandAvailable(command)
    }

    override fun seekToNext() {
        if (repeatOneActive) delegate.seekTo(0L) else super.seekToNext()
    }

    override fun seekToNextMediaItem() {
        if (repeatOneActive) delegate.seekTo(0L) else super.seekToNextMediaItem()
    }

    override fun seekToPrevious() {
        if (previousRestartsCurrent) delegate.seekTo(0L) else super.seekToPrevious()
    }

    override fun seekToPreviousMediaItem() {
        if (previousRestartsCurrent) delegate.seekTo(0L) else super.seekToPreviousMediaItem()
    }
}
