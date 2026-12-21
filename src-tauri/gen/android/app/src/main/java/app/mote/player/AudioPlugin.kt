package app.mote.player

import android.Manifest
import android.app.Activity
import android.app.RecoverableSecurityException
import android.content.ContentUris
import android.content.IntentSender
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.util.LruCache
import androidx.annotation.RequiresApi
import java.util.Locale
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference
import java.util.LinkedHashMap
import android.content.ClipData
import android.content.ComponentName
import android.content.Intent
import android.media.MediaMetadataRetriever
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.util.Base64
import android.util.AtomicFile
import java.io.ByteArrayOutputStream
import java.io.File
import java.nio.charset.StandardCharsets
import java.security.MessageDigest
import android.net.Uri
import android.provider.OpenableColumns
import android.provider.DocumentsContract
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.ActivityResult
import androidx.appcompat.app.AppCompatActivity
import com.google.common.util.concurrent.ListenableFuture
import java.util.concurrent.ConcurrentHashMap
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.common.Timeline
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import org.json.JSONArray
import org.json.JSONObject
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.JSArray
import app.tauri.plugin.Plugin

@InvokeArg
class SeekArgs { var positionMs: Long = 0 }

@InvokeArg
class RepeatModeArgs { lateinit var mode: String }

@InvokeArg
class ShuffleArgs { var enabled: Boolean = false }

@InvokeArg
class TrackArgs { lateinit var uri: String; lateinit var title: String; var artist: String? = null; var album: String? = null; var genre: String? = null; var trackNumber: Int? = null; var discNumber: Int? = null; var year: Int? = null; var id: Long? = null }

@InvokeArg
class BatchTrackQueueArgs { var tracks: Array<TrackArgs> = emptyArray(); var playNext: Boolean = false }

@InvokeArg
class QueueArgs { var tracks: Array<TrackArgs> = emptyArray(); var startIndex: Int = 0 }

@InvokeArg
class ArtworkArgs { lateinit var uri: String; var maxSize: Int? = null }

@InvokeArg
class QueuePageArgs { var offset: Int = 0; var expectedRevision: Long? = null }

@InvokeArg
class QueueSelectionArgs { var index: Int = 0; var revision: Long = 0 }

@InvokeArg
class QueueMoveArgs { var index: Int = 0; var revision: Long = 0; var down: Boolean = false }

@InvokeArg
class QueueRevisionArgs { var revision: Long = 0 }

@InvokeArg
class HistoryAckArgs { var ids: Array<String> = emptyArray() }

@InvokeArg
class SleepTimerArgs { var minutes: Int? = null; var endOfTrack: Boolean = false }

@InvokeArg
class EqualizerArgs { var enabled: Boolean = false; var bandsDb: Array<Double> = emptyArray() }
private data class FolderGrantCleanupResult(
    val releasedCount: Int = 0,
    val deferredCount: Int = 0,
    val failedCount: Int = 0,
)
private data class FolderTrackUriMap(val trackUris: Set<String>, val complete: Boolean)

@InvokeArg
class MediaStoreVolumeStateArgs {
    lateinit var volumeName: String
    lateinit var version: String
    var generation: Long = 0
}

@InvokeArg
class LibraryScanArgs { var states: Array<MediaStoreVolumeStateArgs> = emptyArray() }

@InvokeArg
class InactiveFolderSourceArgs {
    lateinit var sourceUri: String
    var trackUris: Array<String> = emptyArray()
    var mappingComplete: Boolean = true
}

@InvokeArg
class FolderGrantStateArgs {
    var activeUris: Array<String> = emptyArray()
    var completedUri: String? = null
    var inactiveSources: Array<InactiveFolderSourceArgs> = emptyArray()
}

@InvokeArg
class RescanFolderUrisArgs { var uris: Array<String> = emptyArray() }

@InvokeArg
class DeleteTrackArgs { lateinit var uri: String }

@InvokeArg
class ShareTracksArgs { var uris: Array<String> = emptyArray(); var title: String? = null }

private const val MAX_FOLDER_DOCUMENTS = 50000
private const val MAX_FOLDER_TRACKS = 10000
private const val MAX_FOLDER_SOURCES = 500
private const val MAX_URI_LENGTH = 4096
private const val ACTIVE_FOLDER_URIS_KEY = "active-folder-uris"
private const val ACTIVE_FOLDER_URIS_INITIALIZED_KEY = "active-folder-uris-initialized"
private const val INACTIVE_FOLDER_TRACK_MAPS_KEY = "inactive-folder-track-maps"
private const val MAX_INACTIVE_FOLDER_MAP_TRACKS = 50000
private const val MAX_INACTIVE_FOLDER_MAP_BYTES = 2_000_000
private const val EXTRA_TRACK_ID = "mote_track_id"
private val AUDIO_EXTENSIONS = setOf("mp3", "m4a", "m4b", "aac", "flac", "wav", "ogg", "opus", "wma", "aiff", "aif", "alac", "3gp", "amr")

@TauriPlugin(permissions = [
    Permission(alias = "audio", strings = [Manifest.permission.READ_MEDIA_AUDIO]),
    Permission(alias = "storage", strings = [Manifest.permission.READ_EXTERNAL_STORAGE])
])
class AudioPlugin(private val activity: Activity) : Plugin(activity) {
    private data class QueueMutation(val id: Long, val expectedRevision: Long)

    private sealed class ArtworkCacheEntry {
        data class FilePath(val path: String) : ArtworkCacheEntry()
        data object Missing : ArtworkCacheEntry()
    }

    private val scanning = AtomicBoolean(false)
    private val artworkExecutor = Executors.newFixedThreadPool(4)
    private val artworkCache = LruCache<String, ArtworkCacheEntry>(384)
    private val artworkDiskWriteCount = AtomicInteger(0)
    private val safCacheLock = Any()
    private val artworkDiskLock = Any()
    private var webView: WebView? = null
    private var controller: MediaController? = null
    private var connection: ListenableFuture<MediaController>? = null

    override fun load(webView: WebView) {
        super.load(webView)
        this.webView = webView
        val hostActivity = activity as? AppCompatActivity ?: return
        hostActivity.runOnUiThread {
            webView.settings.apply {
                setSupportZoom(false)
                builtInZoomControls = false
                displayZoomControls = false
            }
            hostActivity.onBackPressedDispatcher.addCallback(hostActivity, object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    val activeWebView = this@AudioPlugin.webView
                    if (activeWebView == null) {
                        hostActivity.moveTaskToBack(true)
                        return
                    }
                    activeWebView.evaluateJavascript(
                        "(function(){ try { return Boolean(window.__MOTE_HANDLE_BACK__ && window.__MOTE_HANDLE_BACK__()); } catch (_) { return false; } })()"
                    ) { result ->
                        if (result != "true") {
                            hostActivity.moveTaskToBack(true)
                        }
                    }
                }
            })
        }
    }

    private fun ensurePlaybackServiceStarted() {
        try {
            activity.startService(Intent(activity, PlaybackService::class.java))
        } catch (_: Exception) {
            // If called while backgrounded on Android 12+, MediaController binding + MediaSessionService handles foregrounding.
        }
    }
    private var queueRevision: Long = 0
    private var queueMutationPending = false
    private var queueMutationSequence = 0L
    private var activeQueueMutation: QueueMutation? = null
    private var queueMutationAwaitingTimeline = false
    private var startupGrantCleanupAttempted = false
    private var startupFolderGrantCleanupAttempted = false
    private val pendingAudioSelections = ConcurrentHashMap.newKeySet<Uri>()
    private val pendingFolderSelections = ConcurrentHashMap.newKeySet<Uri>()
    private val folderGrantPreferences by lazy { activity.getSharedPreferences("mote-folder-grants", Activity.MODE_PRIVATE) }
    private val queueHandler = Handler(Looper.getMainLooper())
    private val queueListener = object : Player.Listener {
        override fun onTimelineChanged(timeline: Timeline, reason: Int) {
            queueRevision++
            if (queueMutationPending && queueMutationAwaitingTimeline) {
                queueMutationPending = false
                activeQueueMutation = null
                queueMutationAwaitingTimeline = false
            }
            controller?.let { player ->
                pendingAudioSelections.removeAll(queuedUris(player))
                releaseUnqueuedPersistedFileGrants(player)
                releaseInactivePersistedTreeGrants()
            }
        }
    }

    private fun beginQueueMutation(onTimeout: () -> Unit = {}): QueueMutation? {
        if (queueMutationPending) return null
        val mutation = QueueMutation(++queueMutationSequence, queueRevision)
        queueMutationPending = true
        activeQueueMutation = mutation
        queueMutationAwaitingTimeline = false
        watchQueueMutationTimeout(mutation, onTimeout)
        return mutation
    }

    private fun queueMutationIsCurrent(mutation: QueueMutation): Boolean =
        queueMutationPending && activeQueueMutation?.id == mutation.id

    private fun markQueueMutationSubmitted(mutation: QueueMutation): Boolean {
        if (!queueMutationIsCurrent(mutation)) return false
        queueMutationAwaitingTimeline = true
        return true
    }

    private fun watchQueueMutationTimeout(mutation: QueueMutation, onTimeout: () -> Unit) {
        queueHandler.postDelayed({
            if (queueMutationIsCurrent(mutation)) {
                queueMutationPending = false
                activeQueueMutation = null
                queueMutationAwaitingTimeline = false
                onTimeout()
                controller?.let { player ->
                    pendingAudioSelections.removeAll(queuedUris(player))
                    releaseUnqueuedPersistedFileGrants(player)
                    releaseInactivePersistedTreeGrants()
                    player.removeListener(queueListener)
                }
                connection?.let { MediaController.releaseFuture(it) }
                controller = null
                connection = null
            }
        }, 5000)
    }

    private fun cancelQueueMutation(mutation: QueueMutation? = null) {
        if (!queueMutationPending || (mutation != null && activeQueueMutation?.id != mutation.id)) return
        queueMutationPending = false
        activeQueueMutation = null
        queueMutationAwaitingTimeline = false
        controller?.let { player ->
            releaseUnqueuedPersistedFileGrants(player)
            releaseInactivePersistedTreeGrants()
        }
    }

    private fun withController(invoke: Invoke, onFailure: () -> Unit = {}, action: (MediaController) -> Unit) {
        ensurePlaybackServiceStarted()
        val existing = controller
        if (existing != null && existing.isConnected) {
            runAfterSnapshotRestore(invoke, existing, onFailure, action)
            return
        }
        if (existing != null) { existing.removeListener(queueListener); connection?.let { MediaController.releaseFuture(it) }; controller = null; connection = null }
        val token = SessionToken(activity, ComponentName(activity, PlaybackService::class.java))
        val future = connection ?: MediaController.Builder(activity, token).buildAsync().also { connection = it }
        future.addListener({
            if (connection !== future) {
                onFailure()
                MediaController.releaseFuture(future)
                invoke.reject("The playback connection expired before the command could run.")
                return@addListener
            }
            try { val connected = future.get(); if (controller !== connected) { controller = connected; if (!queueMutationPending) queueRevision++; connected.addListener(queueListener) }; runAfterSnapshotRestore(invoke, connected, onFailure, action) }
            catch (error: Exception) { onFailure(); if (connection === future) connection = null; invoke.reject("Unable to connect to the playback service: ${error.message}") }
        }, ContextCompat.getMainExecutor(activity))
    }

    private fun runAfterSnapshotRestore(invoke: Invoke, connected: MediaController, onFailure: () -> Unit, action: (MediaController) -> Unit) {
        val service = PlaybackService.instance
        if (service == null) {
            try { action(connected) } catch (error: Exception) { onFailure(); invoke.reject("Playback command failed: ${error.message}") }
            return
        }
        service.whenSnapshotRestored { restored ->
            if (!restored || PlaybackService.instance !== service || !connected.isConnected) {
                onFailure()
                invoke.reject("The playback session ended before its saved queue was restored.")
                return@whenSnapshotRestored
            }
            try { action(connected) } catch (error: Exception) {
                onFailure()
                invoke.reject("Playback command failed: ${error.message}")
            }
        }
    }

    private fun queuedUris(player: Player): Set<Uri> {
        val uris = mutableSetOf<Uri>()
        for (index in 0 until player.mediaItemCount) {
            val item = player.getMediaItemAt(index)
            item.localConfiguration?.uri?.let { uris.add(it) }
            item.mediaId.takeIf { it.startsWith("content://") }?.let { uris.add(Uri.parse(it)) }
        }
        return uris
    }

    private fun releaseUnqueuedPersistedFileGrants(queuedPlayer: Player) {
        if (queueMutationPending) return
        val currentQueueUris = queuedUris(queuedPlayer)
        val staleUris = activity.contentResolver.persistedUriPermissions
            .asSequence()
            .filter { permission -> permission.isReadPermission && !DocumentsContract.isTreeUri(permission.uri) }
            .map { permission -> permission.uri }
            .filterNot { it in currentQueueUris || it in pendingAudioSelections }
            .toSet()
        if (staleUris.isEmpty()) return

        val service = PlaybackService.instance ?: return
        service.persistSnapshotThen { persisted ->
            if (!persisted) return@persistSnapshotThen
            activity.runOnUiThread {
                if (PlaybackService.instance !== service) return@runOnUiThread
                val activePlayer = service.activePlayer ?: return@runOnUiThread
                val liveQueueUris = queuedUris(activePlayer)
                staleUris.filterNot { it in liveQueueUris || it in pendingAudioSelections }.forEach { uri ->
                    try {
                        activity.contentResolver.releasePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    } catch (_: SecurityException) {
                        // It may have been released elsewhere while the snapshot was being written.
                    }
                }
            }
        }
    }

    private fun readInactiveFolderTrackMaps(): MutableMap<String, FolderTrackUriMap> {
        val encoded = folderGrantPreferences.getString(INACTIVE_FOLDER_TRACK_MAPS_KEY, null)
            ?: return mutableMapOf()
        return try {
            val root = JSONObject(encoded)
            val maps = mutableMapOf<String, FolderTrackUriMap>()
            val keys = root.keys()
            while (keys.hasNext()) {
                val sourceUri = keys.next()
                val entry = root.optJSONObject(sourceUri) ?: continue
                val uriArray = entry.optJSONArray("trackUris") ?: JSONArray()
                val uris = mutableSetOf<String>()
                for (index in 0 until uriArray.length()) {
                    val uri = uriArray.optString(index)
                    if (uri.isNotBlank()) uris.add(uri)
                }
                maps[sourceUri] = FolderTrackUriMap(uris, entry.optBoolean("complete", false))
            }
            maps
        } catch (_: Exception) {
            mutableMapOf()
        }
    }

    private fun writeInactiveFolderTrackMaps(maps: Map<String, FolderTrackUriMap>): Boolean {
        val root = JSONObject()
        maps.forEach { (sourceUri, map) ->
            val trackUris = JSONArray()
            map.trackUris.forEach { uri -> trackUris.put(uri) }
            root.put(
                sourceUri,
                JSONObject()
                    .put("complete", map.complete)
                    .put("trackUris", trackUris),
            )
        }
        return folderGrantPreferences.edit().putString(INACTIVE_FOLDER_TRACK_MAPS_KEY, root.toString()).commit()
    }

    private fun syncInactiveFolderTrackMaps(args: FolderGrantStateArgs, activeUris: Set<String>): Boolean {
        val persistedTreeUris = activity.contentResolver.persistedUriPermissions
            .asSequence()
            .filter { permission -> permission.isReadPermission && DocumentsContract.isTreeUri(permission.uri) }
            .map { permission -> permission.uri.toString() }
            .toSet()
        val provided = args.inactiveSources.associateBy { it.sourceUri }
        val previous = readInactiveFolderTrackMaps()
        val maps = mutableMapOf<String, FolderTrackUriMap>()
        for (sourceUri in persistedTreeUris) {
            if (sourceUri in activeUris) continue
            val source = provided[sourceUri]
            maps[sourceUri] = when {
                source != null -> FolderTrackUriMap(source.trackUris.toSet(), source.mappingComplete)
                previous.containsKey(sourceUri) -> previous.getValue(sourceUri)
                else -> FolderTrackUriMap(emptySet(), complete = false)
            }
        }
        return writeInactiveFolderTrackMaps(maps)
    }

    private fun releaseInactivePersistedTreeGrants(onComplete: (FolderGrantCleanupResult) -> Unit = {}) {
        val complete = { result: FolderGrantCleanupResult ->
            activity.runOnUiThread { onComplete(result) }
        }
        if (!folderGrantPreferences.getBoolean(ACTIVE_FOLDER_URIS_INITIALIZED_KEY, false)) {
            complete(FolderGrantCleanupResult(failedCount = 1))
            return
        }
        val activeUris = folderGrantPreferences.getStringSet(ACTIVE_FOLDER_URIS_KEY, emptySet()).orEmpty()
        val staleUris = activity.contentResolver.persistedUriPermissions
            .asSequence()
            .filter { permission -> permission.isReadPermission && DocumentsContract.isTreeUri(permission.uri) }
            .map { permission -> permission.uri }
            .filterNot { uri -> uri.toString() in activeUris || uri in pendingFolderSelections }
            .toSet()
        if (staleUris.isEmpty()) {
            complete(FolderGrantCleanupResult())
            return
        }

        val service = PlaybackService.instance
        if (service == null) {
            complete(FolderGrantCleanupResult(failedCount = staleUris.size))
            return
        }
        service.persistSnapshotThen { persisted ->
            if (!persisted) {
                complete(FolderGrantCleanupResult(failedCount = staleUris.size))
                return@persistSnapshotThen
            }
            activity.runOnUiThread {
                if (PlaybackService.instance !== service || !service.isSnapshotRestoreComplete) {
                    onComplete(FolderGrantCleanupResult(failedCount = staleUris.size))
                    return@runOnUiThread
                }
                val activePlayer = service.activePlayer
                if (activePlayer == null) {
                    onComplete(FolderGrantCleanupResult(failedCount = staleUris.size))
                    return@runOnUiThread
                }
                val currentActiveUris = folderGrantPreferences.getStringSet(ACTIVE_FOLDER_URIS_KEY, emptySet()).orEmpty()
                val trackMaps = readInactiveFolderTrackMaps()
                var released = 0
                var deferred = 0
                var failed = 0
                staleUris.forEach { uri ->
                    if (uri.toString() in currentActiveUris || uri in pendingFolderSelections) return@forEach
                    if (queueDependsOnTree(activePlayer, uri, trackMaps[uri.toString()])) {
                        deferred++
                        return@forEach
                    }
                    val stillPersisted = {
                        activity.contentResolver.persistedUriPermissions.any { permission ->
                            permission.uri == uri && permission.isReadPermission
                        }
                    }
                    if (!stillPersisted()) {
                        released++
                        return@forEach
                    }
                    try {
                        activity.contentResolver.releasePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
                        if (stillPersisted()) failed++ else {
                            released++
                            trackMaps.remove(uri.toString())
                        }
                    } catch (_: SecurityException) {
                        if (stillPersisted()) failed++ else {
                            released++
                            trackMaps.remove(uri.toString())
                        }
                    }
                }
                if (!writeInactiveFolderTrackMaps(trackMaps)) failed++
                onComplete(FolderGrantCleanupResult(released, deferred, failed))
            }
        }
    }

    private fun queueDependsOnTree(player: Player, treeUri: Uri, trackMap: FolderTrackUriMap?): Boolean {
        if (queueMutationPending) return true
        val treeSegments = treeUri.pathSegments
        for (index in 0 until player.mediaItemCount) {
            val item = player.getMediaItemAt(index)
            val itemUris = listOfNotNull(
                item.localConfiguration?.uri,
                item.mediaId.takeIf { it.startsWith("content://") }?.let(Uri::parse),
            )
            if (itemUris.any { itemUri ->
                    itemUri.authority == treeUri.authority &&
                        itemUri.pathSegments.size >= treeSegments.size &&
                        itemUri.pathSegments.take(treeSegments.size) == treeSegments
                }) return true
            val mappedUris = trackMap?.trackUris
            if (mappedUris?.contains(item.mediaId) == true ||
                item.localConfiguration?.uri?.toString()?.let { mappedUris?.contains(it) } == true
            ) return true
        }
        return player.mediaItemCount > 0 && trackMap?.complete != true
    }

    @Command fun reconcileFolderGrants(invoke: Invoke) {
        val args = invoke.parseArgs(FolderGrantStateArgs::class.java)
        if (args.activeUris.size > MAX_FOLDER_SOURCES || args.inactiveSources.size > MAX_FOLDER_SOURCES) {
            invoke.reject("Too many music folder sources.")
            return
        }
        val activeUris = mutableSetOf<String>()
        for (value in args.activeUris) {
            val uri = Uri.parse(value)
            if (value.length > MAX_URI_LENGTH || uri.scheme != "content" || !DocumentsContract.isTreeUri(uri)) {
                invoke.reject("Invalid registered folder URI.")
                return
            }
            activeUris.add(uri.toString())
        }
        val inactiveUris = mutableSetOf<String>()
        var mappedTrackCount = 0
        var mappedUriBytes = 0
        for (source in args.inactiveSources) {
            val sourceUri = Uri.parse(source.sourceUri)
            if (source.sourceUri.length > MAX_URI_LENGTH || sourceUri.scheme != "content" || !DocumentsContract.isTreeUri(sourceUri) || !inactiveUris.add(sourceUri.toString())) {
                invoke.reject("Invalid inactive folder source mapping.")
                return
            }
            if (source.trackUris.size > MAX_FOLDER_TRACKS || (!source.mappingComplete && source.trackUris.isNotEmpty())) {
                invoke.reject("Invalid inactive folder track mapping.")
                return
            }
            for (trackUriText in source.trackUris) {
                val trackUri = Uri.parse(trackUriText)
                mappedTrackCount++
                mappedUriBytes += trackUriText.length
                if (trackUriText.length > MAX_URI_LENGTH || trackUri.scheme != "content" ||
                    mappedTrackCount > MAX_INACTIVE_FOLDER_MAP_TRACKS || mappedUriBytes > MAX_INACTIVE_FOLDER_MAP_BYTES
                ) {
                    invoke.reject("Inactive folder track mapping is too large or invalid.")
                    return
                }
            }
        }
        val completedUri = args.completedUri?.takeIf { it.isNotBlank() }?.let(Uri::parse)
        if (args.completedUri != null && (args.completedUri!!.length > MAX_URI_LENGTH || completedUri?.let { DocumentsContract.isTreeUri(it) } != true)) {
            invoke.reject("Invalid completed folder URI.")
            return
        }
        if (!folderGrantPreferences.edit()
                .putStringSet(ACTIVE_FOLDER_URIS_KEY, activeUris)
                .putBoolean(ACTIVE_FOLDER_URIS_INITIALIZED_KEY, true)
                .commit()) {
            invoke.reject("Could not save registered folder permissions.")
            return
        }
        if (!syncInactiveFolderTrackMaps(args, activeUris)) {
            invoke.reject("Could not save inactive folder track mappings.")
            return
        }
        pendingFolderSelections.removeAll(activeUris.map { Uri.parse(it) }.toSet())
        completedUri?.let { pendingFolderSelections.remove(it) }

        withController(invoke) { player ->
            val service = PlaybackService.instance
            if (service == null || !service.isSnapshotRestoreComplete) {
                invoke.reject("The playback queue is not ready for folder permission cleanup.")
                return@withController
            }
            releaseInactivePersistedTreeGrants { result ->
                invoke.resolve(JSObject().apply {
                    put("releasedCount", result.releasedCount)
                    put("deferredCount", result.deferredCount)
                    put("failedCount", result.failedCount)
                })
            }
        }
    }

    @Command
    fun chooseAudio(invoke: Invoke) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "audio/*"
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
        }
        try { startActivityForResult(invoke, intent, "audioSelected") }
        catch (error: Exception) { invoke.reject("Unable to open the file picker: ${error.message}") }
    }

    @Command
    fun scanFolder(invoke: Invoke) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION or Intent.FLAG_GRANT_PREFIX_URI_PERMISSION)
        }
        try { startActivityForResult(invoke, intent, "folderSelected") }
        catch (error: Exception) { invoke.reject("Unable to open the folder picker: ${error.message}") }
    }

    @ActivityCallback
    private fun folderSelected(invoke: Invoke, result: ActivityResult) {
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || uri == null) {
            invoke.resolve(JSObject().apply { put("cancelled", true) })
            return
        }
        val grantedFlags = result.data?.flags?.and(Intent.FLAG_GRANT_READ_URI_PERMISSION) ?: 0
        if (grantedFlags == 0 || !DocumentsContract.isTreeUri(uri) || uri.toString().length > MAX_URI_LENGTH) { invoke.reject("Android did not grant valid read access to this folder."); return }
        try { activity.contentResolver.takePersistableUriPermission(uri, grantedFlags) }
        catch (error: Exception) { invoke.reject("Unable to keep access to this folder: ${error.message}"); return }
        pendingFolderSelections.add(uri)

        Thread {
            try {
                val resultObj = scanRegisteredFolder(uri).apply { put("cancelled", false) }
                activity.runOnUiThread {
                    invoke.resolve(resultObj)
                }
            } catch (error: Exception) {
                pendingFolderSelections.remove(uri)
                try { activity.contentResolver.releasePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION) } catch (_: SecurityException) { }
                activity.runOnUiThread {
                    invoke.reject("Could not scan this folder: ${error.message}")
                }
            }
        }.start()
    }

    @Command
    fun rescanFolders(invoke: Invoke) {
        val args = invoke.parseArgs(RescanFolderUrisArgs::class.java)
        if (args.uris.size > MAX_FOLDER_SOURCES) {
            invoke.reject("Too many music folder sources.")
            return
        }
        val treeUris = LinkedHashMap<String, Uri>(args.uris.size)
        for (value in args.uris) {
            val uri = Uri.parse(value)
            if (value.length > MAX_URI_LENGTH || uri.scheme != "content" || !DocumentsContract.isTreeUri(uri)) {
                invoke.reject("Invalid registered folder URI.")
                return
            }
            val key = uri.toString()
            if (!treeUris.containsKey(key)) treeUris[key] = uri
        }
        Thread({
            val folders = JSArray()
            for (uri in treeUris.values) {
                try {
                    folders.put(scanRegisteredFolder(uri))
                } catch (_: Exception) {
                    // Skip folders whose permission was revoked or whose storage provider is unreachable.
                }
            }
            activity.runOnUiThread {
                invoke.resolve(JSObject().apply { put("folders", folders) })
            }
        }, "MoteFolderRescan").start()
    }

    private fun scanRegisteredFolder(treeUri: Uri): JSObject {
        val rootId = DocumentsContract.getTreeDocumentId(treeUri)
        val rootDocument = DocumentsContract.buildDocumentUriUsingTree(treeUri, rootId)
        val displayName = activity.contentResolver.query(rootDocument, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
            if (cursor.moveToFirst()) cursor.getString(0)?.takeIf { it.isNotBlank() } else null
        } ?: "Music folder"
        val tracks = scanFolderTree(treeUri, rootId)
        return JSObject().apply {
            put("sourceUri", treeUri.toString())
            put("displayName", displayName)
            put("tracks", tracks)
        }
    }

    private fun readSafFolderCache(): JSONObject {
        val file = File(activity.cacheDir, "saf-folder-cache.json")
        if (!file.isFile || file.length() > 8 * 1024 * 1024) return JSONObject()
        return try {
            AtomicFile(file).openRead().use { input ->
                JSONObject(input.readBytes().toString(StandardCharsets.UTF_8))
            }
        } catch (_: Exception) {
            JSONObject()
        }
    }

    private fun writeSafFolderCache(cache: JSONObject) {
        val file = File(activity.cacheDir, "saf-folder-cache.json")
        val atomic = AtomicFile(file)
        val trimmed = if (cache.length() > MAX_FOLDER_TRACKS) {
            val next = JSONObject()
            val keys = cache.keys()
            var count = 0
            while (keys.hasNext() && count < MAX_FOLDER_TRACKS) {
                val k = keys.next()
                next.put(k, cache.get(k))
                count++
            }
            next
        } else cache
        val bytes = trimmed.toString().toByteArray(StandardCharsets.UTF_8)
        if (bytes.size > 8 * 1024 * 1024) return
        var stream: java.io.FileOutputStream? = null
        try {
            stream = atomic.startWrite()
            stream.write(bytes)
            atomic.finishWrite(stream)
            stream = null
        } catch (_: Exception) {
            if (stream != null) try { atomic.failWrite(stream) } catch (_: Exception) { }
        }
    }

    private fun scanFolderTree(treeUri: Uri, rootId: String): JSArray {
        val tracks = JSArray()
        val pendingDirectories = mutableListOf(rootId)
        val visitedDirectories = mutableSetOf<String>()
        var visitedDocuments = 0
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
            OpenableColumns.DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_LAST_MODIFIED,
            DocumentsContract.Document.COLUMN_SIZE
        )
        val safCache = synchronized(safCacheLock) { readSafFolderCache() }
        var safCacheDirty = false
        while (pendingDirectories.isNotEmpty()) {
            val parentId = pendingDirectories.removeAt(pendingDirectories.lastIndex)
            if (!visitedDirectories.add(parentId)) continue
            val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentId)
            val cursor = activity.contentResolver.query(childrenUri, projection, null, null, null)
                ?: throw IllegalStateException("The selected folder provider returned no result")
            cursor.use {
                val idColumn = it.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
                val mimeColumn = it.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_MIME_TYPE)
                val nameColumn = it.getColumnIndexOrThrow(OpenableColumns.DISPLAY_NAME)
                val modifiedColumn = it.getColumnIndex(DocumentsContract.Document.COLUMN_LAST_MODIFIED)
                val sizeColumn = it.getColumnIndex(DocumentsContract.Document.COLUMN_SIZE)
                while (it.moveToNext()) {
                    visitedDocuments++
                    if (visitedDocuments > MAX_FOLDER_DOCUMENTS) throw IllegalStateException("This folder contains too many documents to scan safely")
                    val documentId = it.getString(idColumn) ?: continue
                    val mimeType = it.getString(mimeColumn).orEmpty()
                    val name = it.getString(nameColumn)?.takeIf { value -> value.isNotBlank() } ?: "Unknown audio"
                    if (mimeType == DocumentsContract.Document.MIME_TYPE_DIR) {
                        pendingDirectories.add(documentId)
                    } else if (isAudioDocument(mimeType, name)) {
                        if (tracks.length() >= MAX_FOLDER_TRACKS) throw IllegalStateException("This build supports folders with up to 10,000 audio files")
                        val documentUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, documentId)
                        val docKey = documentUri.toString()
                        val lastModified = if (modifiedColumn >= 0 && !it.isNull(modifiedColumn)) it.getLong(modifiedColumn) else 0L
                        val docSize = if (sizeColumn >= 0 && !it.isNull(sizeColumn)) it.getLong(sizeColumn) else -1L
                        val cachedEntry = if (lastModified > 0L) safCache.optJSONObject(docKey) else null
                        val cachedTrack = if (
                            cachedEntry != null &&
                            cachedEntry.optLong("lastModified", -1L) == lastModified &&
                            cachedEntry.optLong("size", -2L) == docSize
                        ) cachedEntry.optJSONObject("track") else null
                        if (cachedTrack != null) {
                            tracks.put(JSObject(cachedTrack.toString()))
                        } else {
                            val trackObj = readAudioDocument(documentUri, name)
                            tracks.put(trackObj)
                            if (lastModified > 0L) {
                                safCache.put(
                                    docKey,
                                    JSONObject()
                                        .put("lastModified", lastModified)
                                        .put("size", docSize)
                                        .put("track", JSONObject(trackObj.toString()))
                                )
                                safCacheDirty = true
                            }
                        }
                    }
                }
            }
        }
        if (safCacheDirty) {
            synchronized(safCacheLock) { writeSafFolderCache(safCache) }
        }
        return tracks
    }

    private fun isAudioDocument(mimeType: String, name: String): Boolean {
        if (mimeType.startsWith("audio/", ignoreCase = true)) return true
        val extension = name.substringAfterLast('.', "").lowercase()
        return extension in AUDIO_EXTENSIONS
    }

    private fun readAudioDocument(documentUri: Uri, fileName: String): JSObject {
        val fallbackTitle = fileName.substringBeforeLast('.', fileName).ifBlank { "Unknown title" }
        var title = fallbackTitle
        var artist: String? = null
        var album: String? = null
        var genre: String? = null
        var trackNumber: Int? = null
        var discNumber: Int? = null
        var year: Int? = null
        var duration: Long? = null
        val retriever = MediaMetadataRetriever()
        try {
            retriever.setDataSource(activity, documentUri)
            title = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_TITLE)?.takeIf { it.isNotBlank() } ?: fallbackTitle
            artist = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_ARTIST)?.takeUnless { it.isBlank() || it == "<unknown>" }
            album = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_ALBUM)?.takeUnless { it.isBlank() || it == "<unknown>" }
            genre = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_GENRE)?.trim()?.takeUnless { it.isEmpty() || it == "<unknown>" }
            trackNumber = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_CD_TRACK_NUMBER)?.substringBefore('/')?.trim()?.toIntOrNull()?.takeIf { it > 0 }
            discNumber = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DISC_NUMBER)?.substringBefore('/')?.trim()?.toIntOrNull()?.takeIf { it > 0 }
            year = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_YEAR)?.trim()?.take(4)?.toIntOrNull()?.takeIf { it in 1000..9999 }
            duration = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)?.toLongOrNull()?.coerceAtLeast(0)
        } catch (_: Exception) {
            // Keep an indexed filename when a provider or file has unreadable embedded metadata.
        } finally {
            try { retriever.release() } catch (_: Exception) { }
        }
        val mediaUri = if (Build.VERSION.SDK_INT >= 29) {
            try { MediaStore.getMediaUri(activity, documentUri) } catch (_: Exception) { null }
        } else null
        val resultUri = mediaUri ?: documentUri
        return JSObject().apply {
            put("uri", resultUri.toString())
            put("title", title)
            if (artist != null) put("artist", artist)
            if (album != null) put("album", album)
            if (genre != null) put("genre", genre)
            if (trackNumber != null) put("trackNumber", trackNumber)
            if (discNumber != null) put("discNumber", discNumber)
            if (year != null) put("year", year)
            if (duration != null) put("durationMs", duration)
        }
    }

    @ActivityCallback
    private fun audioSelected(invoke: Invoke, result: ActivityResult) {
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || uri == null) { invoke.resolve(JSObject().apply { put("cancelled", true) }); return }
        val mutationRevision = beginQueueMutation(onTimeout = { pendingAudioSelections.remove(uri) })
        if (mutationRevision == null) {
            invoke.reject("The playback queue is updating. Please try again.")
            return
        }
        pendingAudioSelections.add(uri)
        val resultFlags = result.data?.flags ?: 0
        val readGrant = resultFlags and Intent.FLAG_GRANT_READ_URI_PERMISSION
        if (readGrant != 0 && resultFlags and Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION != 0) {
            try { activity.contentResolver.takePersistableUriPermission(uri, readGrant) }
            catch (_: Exception) { /* Keep this selection usable for the current session if persistence is unavailable. */ }
        }
        // Document providers can perform slow I/O; keep their query off the UI thread.
        Thread {
            try {
                val title = activity.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
                    if (cursor.moveToFirst()) cursor.getString(0) else null
                } ?: "Selected audio"
                activity.runOnUiThread {
                    withController(invoke, onFailure = {
                        pendingAudioSelections.remove(uri)
                        cancelQueueMutation(mutationRevision)
                    }) { player ->
                        if (!queueMutationIsCurrent(mutationRevision)) {
                            pendingAudioSelections.remove(uri)
                            cancelQueueMutation(mutationRevision)
                            invoke.reject("The playback queue changed before the selected song could be opened.")
                            return@withController
                        }
                        val metadata = MediaMetadata.Builder().setTitle(title).build()
                        if (!markQueueMutationSubmitted(mutationRevision)) {
                            pendingAudioSelections.remove(uri)
                            cancelQueueMutation(mutationRevision)
                            invoke.reject("The playback queue changed before the selected song could be opened.")
                            return@withController
                        }
                        player.setMediaItem(MediaItem.Builder().setMediaId(uri.toString()).setUri(uri).setMediaMetadata(metadata).build())
                        player.prepare()
                        player.play()
                        invoke.resolve(JSObject().apply { put("cancelled", false) })
                    }
                }
            } catch (error: Exception) {
                activity.runOnUiThread {
                    pendingAudioSelections.remove(uri)
                    cancelQueueMutation(mutationRevision)
                    invoke.reject("Unable to open this audio file: ${error.message}")
                }
            }
        }.start()
    }

    private fun audioPermission(): String = if (Build.VERSION.SDK_INT >= 33) Manifest.permission.READ_MEDIA_AUDIO else Manifest.permission.READ_EXTERNAL_STORAGE
    private fun hasAudioPermission(): Boolean = ContextCompat.checkSelfPermission(activity, audioPermission()) == PackageManager.PERMISSION_GRANTED

    private fun mediaStoreAudioSelection(extraCondition: String? = null): String {
        val base = buildString {
            append("(")
            append("${MediaStore.Audio.Media.IS_MUSIC} != 0")
            append(" OR (${MediaStore.Audio.Media.MIME_TYPE} LIKE 'audio/%'")
            if (Build.VERSION.SDK_INT >= 29) {
                append(" AND (${MediaStore.Audio.Media.IS_RINGTONE} = 0 OR ${MediaStore.Audio.Media.IS_RINGTONE} IS NULL)")
                append(" AND (${MediaStore.Audio.Media.IS_NOTIFICATION} = 0 OR ${MediaStore.Audio.Media.IS_NOTIFICATION} IS NULL)")
                append(" AND (${MediaStore.Audio.Media.IS_ALARM} = 0 OR ${MediaStore.Audio.Media.IS_ALARM} IS NULL)")
            }
            append("))")
        }
        return if (extraCondition.isNullOrBlank()) base else "$base AND ($extraCondition)"
    }

    @Command
    fun checkAudioPermission(invoke: Invoke) {
        invoke.resolve(JSObject().apply { put("granted", hasAudioPermission()) })
    }

    @Command
    fun scanLibraryIfPermitted(invoke: Invoke) {
        if (hasAudioPermission()) {
            scanGranted(invoke)
        } else {
            invoke.resolve(JSObject().apply {
                put("permitted", false)
                put("volumes", JSArray())
            })
        }
    }

    @Command
    fun scanLibrary(invoke: Invoke) {
        if (hasAudioPermission()) scanGranted(invoke)
        else requestPermissionForAlias(if (Build.VERSION.SDK_INT >= 33) "audio" else "storage", invoke, "scanPermissionResult")
    }

    @PermissionCallback
    private fun scanPermissionResult(invoke: Invoke) {
        if (hasAudioPermission()) scanGranted(invoke) else invoke.reject("Music access was not granted. Your existing library was not changed.")
    }

    private fun scanGranted(invoke: Invoke) {
        if (!scanning.compareAndSet(false, true)) { invoke.reject("A library scan is already running."); return }
        val args = try {
            invoke.parseArgs(LibraryScanArgs::class.java)
        } catch (error: Exception) {
            scanning.set(false)
            invoke.reject("Could not scan music: ${error.message}")
            return
        }
        Thread {
            try {
                val knownStates = args.states.associateBy { state -> state.volumeName }
                val volumes = if (Build.VERSION.SDK_INT >= 29) {
                    MediaStore.getExternalVolumeNames(activity).toList().sorted()
                } else listOf("external")
                if (volumes.isEmpty()) throw IllegalStateException("No readable music storage volumes were found")

                val volumeResults = JSArray()
                var indexedUris = 0
                var changedTracks = 0
                for (volumeName in volumes) {
                    val collection = if (Build.VERSION.SDK_INT >= 29) {
                        MediaStore.Audio.Media.getContentUri(volumeName)
                    } else MediaStore.Audio.Media.EXTERNAL_CONTENT_URI
                    val version = if (Build.VERSION.SDK_INT >= 29) {
                        try { MediaStore.getVersion(activity, volumeName) } catch (_: Exception) { "unknown" }
                    } else "legacy"
                    val generation = if (Build.VERSION.SDK_INT >= 30) {
                        try { MediaStore.getGeneration(activity, volumeName) } catch (_: Exception) { 0L }
                    } else 0L
                    val previous = knownStates[volumeName]
                    val fullScan = Build.VERSION.SDK_INT < 30 || previous == null || previous.version != version || generation < previous.generation
                    val tracks = JSArray()
                    val baseProjection = mutableListOf(
                        MediaStore.Audio.Media._ID,
                        MediaStore.Audio.Media.TITLE,
                        MediaStore.Audio.Media.ARTIST,
                        MediaStore.Audio.Media.ALBUM,
                        MediaStore.Audio.Media.DURATION,
                        MediaStore.Audio.Media.TRACK,
                        MediaStore.Audio.Media.YEAR,
                        MediaStore.Audio.Media.DISPLAY_NAME
                    )
                    val extendedProjection = baseProjection.toMutableList().apply {
                        if (Build.VERSION.SDK_INT >= 30) {
                            add(MediaStore.Audio.Media.GENRE)
                            add(MediaStore.Audio.Media.DISC_NUMBER)
                            add(MediaStore.MediaColumns.GENERATION_MODIFIED)
                        }
                    }
                    val selection = if (fullScan) {
                        mediaStoreAudioSelection()
                    } else {
                        mediaStoreAudioSelection("${MediaStore.MediaColumns.GENERATION_MODIFIED} > ?")
                    }
                    val selectionArgs = if (fullScan) null else arrayOf(previous!!.generation.toString())
                    val sortOrder = "${MediaStore.Audio.Media.DATE_ADDED} ASC, ${MediaStore.Audio.Media._ID} ASC"
                    val cursor = try {
                        activity.contentResolver.query(collection, extendedProjection.toTypedArray(), selection, selectionArgs, sortOrder)
                    } catch (_: Exception) {
                        // Fall back to base projection on custom OEM Android ROMs that reject GENRE or DISC_NUMBER
                        activity.contentResolver.query(collection, baseProjection.toTypedArray(), mediaStoreAudioSelection(), null, sortOrder)
                    } ?: continue
                    cursor.use {
                        val idColumn = it.getColumnIndexOrThrow(MediaStore.Audio.Media._ID)
                        val titleColumn = it.getColumnIndex(MediaStore.Audio.Media.TITLE)
                        val displayNameColumn = it.getColumnIndex(MediaStore.Audio.Media.DISPLAY_NAME)
                        val artistColumn = it.getColumnIndex(MediaStore.Audio.Media.ARTIST)
                        val albumColumn = it.getColumnIndex(MediaStore.Audio.Media.ALBUM)
                        val durationColumn = it.getColumnIndex(MediaStore.Audio.Media.DURATION)
                        val trackColumn = it.getColumnIndex(MediaStore.Audio.Media.TRACK)
                        val yearColumn = it.getColumnIndex(MediaStore.Audio.Media.YEAR)
                        val genreColumn = if (Build.VERSION.SDK_INT >= 30) it.getColumnIndex(MediaStore.Audio.Media.GENRE) else -1
                        val discColumn = if (Build.VERSION.SDK_INT >= 30) it.getColumnIndex(MediaStore.Audio.Media.DISC_NUMBER) else -1
                        while (it.moveToNext()) {
                            if (changedTracks++ >= 10000) throw IllegalStateException("This build supports scans of up to 10,000 audio files. Your existing library was not changed.")
                            val track = JSObject()
                            track.put("uri", ContentUris.withAppendedId(collection, it.getLong(idColumn)).toString())
                            val rawTitle = if (titleColumn >= 0 && !it.isNull(titleColumn)) it.getString(titleColumn)?.takeIf { value -> value.isNotBlank() } else null
                            val fallbackName = if (displayNameColumn >= 0 && !it.isNull(displayNameColumn)) {
                                it.getString(displayNameColumn)?.substringBeforeLast('.')?.takeIf { value -> value.isNotBlank() }
                            } else null
                            track.put("title", rawTitle ?: fallbackName ?: "Unknown title")
                            if (artistColumn >= 0 && !it.isNull(artistColumn)) {
                                track.put("artist", it.getString(artistColumn)?.takeUnless { value -> value == "<unknown>" })
                            }
                            if (albumColumn >= 0 && !it.isNull(albumColumn)) {
                                track.put("album", it.getString(albumColumn)?.takeUnless { value -> value == "<unknown>" })
                            }
                            if (genreColumn >= 0 && !it.isNull(genreColumn)) {
                                it.getString(genreColumn)?.trim()?.takeUnless { value -> value.isEmpty() || value == "<unknown>" }?.let { value -> track.put("genre", value) }
                            }
                            if (trackColumn >= 0 && !it.isNull(trackColumn)) {
                                val rawTrack = it.getInt(trackColumn)
                                val parsedTrack = if (rawTrack >= 1000) rawTrack % 1000 else rawTrack
                                val parsedDisc = if (rawTrack >= 1000) rawTrack / 1000 else null
                                if (parsedTrack > 0) track.put("trackNumber", parsedTrack)
                                if (parsedDisc != null && parsedDisc > 0) track.put("discNumber", parsedDisc)
                            }
                            if (discColumn >= 0 && !it.isNull(discColumn)) {
                                it.getString(discColumn)?.substringBefore('/')?.trim()?.toIntOrNull()?.takeIf { value -> value > 0 }?.let { value -> track.put("discNumber", value) }
                            }
                            if (yearColumn >= 0 && !it.isNull(yearColumn)) {
                                it.getInt(yearColumn).takeIf { value -> value in 1000..9999 }?.let { value -> track.put("year", value) }
                            }
                            if (durationColumn >= 0 && !it.isNull(durationColumn)) {
                                track.put("durationMs", it.getLong(durationColumn).coerceAtLeast(0))
                            }
                            tracks.put(track)
                        }
                    }

                    // Keep a lightweight full URI inventory for safe removal reconciliation.
                    // Metadata is queried only for changed rows after a volume's first sync.
                    val presentUris = JSArray()
                    val inventory = try {
                        activity.contentResolver.query(
                            collection,
                            arrayOf(MediaStore.Audio.Media._ID),
                            mediaStoreAudioSelection(),
                            null,
                            sortOrder
                        )
                    } catch (_: Exception) { null } ?: continue
                    inventory.use {
                        val idColumn = it.getColumnIndexOrThrow(MediaStore.Audio.Media._ID)
                        while (it.moveToNext()) {
                            if (indexedUris++ >= 10000) throw IllegalStateException("This build supports libraries of up to 10,000 audio files. Your existing library was not changed.")
                            presentUris.put(ContentUris.withAppendedId(collection, it.getLong(idColumn)).toString())
                        }
                    }

                    val volume = JSObject()
                    volume.put("volumeName", volumeName)
                    volume.put("displayName", if (volumeName == MediaStore.VOLUME_EXTERNAL_PRIMARY) "Device music" else "External storage")
                    volume.put("version", version)
                    volume.put("generation", generation)
                    volume.put("tracks", tracks)
                    volume.put("presentUris", presentUris)
                    volumeResults.put(volume)
                }
                if (!hasAudioPermission()) throw SecurityException("Music permission was revoked during the scan")
                activity.runOnUiThread {
                    invoke.resolve(JSObject().apply { put("volumes", volumeResults) })
                }
            } catch (error: Exception) {
                activity.runOnUiThread {
                    invoke.reject("Could not scan music: ${error.message}")
                }
            } finally {
                scanning.set(false)
            }
        }.start()
    }

    private fun buildMediaItem(track: TrackArgs, fallbackTrackId: Long? = null): MediaItem {
        val resolvedId = track.id?.takeIf { it > 0L } ?: fallbackTrackId?.takeIf { it > 0L }
        val extras = Bundle().apply {
            resolvedId?.let { putLong(EXTRA_TRACK_ID, it) }
        }
        val metadata = MediaMetadata.Builder()
            .setTitle(track.title)
            .setArtist(track.artist)
            .setAlbumTitle(track.album)
            .setExtras(extras)
            .build()
        return MediaItem.Builder()
            .setMediaId(track.uri)
            .setUri(track.uri)
            .setMediaMetadata(metadata)
            .build()
    }

    @Command
    fun playTrack(invoke: Invoke) {
        val args = invoke.parseArgs(TrackArgs::class.java)
        val mutationRevision = beginQueueMutation()
        if (mutationRevision == null) {
            invoke.reject("The playback queue is updating. Please try again.")
            return
        }
        withController(invoke, onFailure = { cancelQueueMutation(mutationRevision) }) { player ->
            if (!queueMutationIsCurrent(mutationRevision)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed before the song could be opened.")
                return@withController
            }
            val item = buildMediaItem(args)
            if (!markQueueMutationSubmitted(mutationRevision)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed before the song could be opened.")
                return@withController
            }
            player.setMediaItem(item)
            player.prepare()
            player.play()
            invoke.resolve()
        }
    }

    @Command
    fun appendTrack(invoke: Invoke) = addTrackToQueue(invoke, false)

    @Command
    fun playNextTrack(invoke: Invoke) = addTrackToQueue(invoke, true)

    @Command
    fun appendTracks(invoke: Invoke) {
        val args = invoke.parseArgs(BatchTrackQueueArgs::class.java)
        if (args.tracks.isEmpty() || args.tracks.size > 10000 || args.tracks.any { it.uri.isBlank() }) {
            invoke.reject("Invalid queue tracks.")
            return
        }
        queueTracksToActiveQueue(invoke, args.tracks.toList(), args.playNext)
    }

    private fun addTrackToQueue(invoke: Invoke, playNext: Boolean) {
        val args = invoke.parseArgs(TrackArgs::class.java)
        queueTracksToActiveQueue(invoke, listOf(args), playNext)
    }

    private fun queueTracksToActiveQueue(invoke: Invoke, tracks: List<TrackArgs>, playNext: Boolean) {
        val mutationRevision = beginQueueMutation()
        if (mutationRevision == null) {
            invoke.reject("The playback queue is updating. Please try again.")
            return
        }
        withController(invoke, onFailure = { cancelQueueMutation(mutationRevision) }) { player ->
            if (!queueMutationIsCurrent(mutationRevision)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed before the tracks could be queued.")
                return@withController
            }
            if (!player.isCommandAvailable(Player.COMMAND_GET_TIMELINE) || !player.isCommandAvailable(Player.COMMAND_CHANGE_MEDIA_ITEMS)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue cannot be edited.")
                return@withController
            }
            if (player.currentMediaItem == null) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("Play a song before adding to the queue.")
                return@withController
            }
            if (player.mediaItemCount + tracks.size > 10000) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The queue is limited to 10,000 songs.")
                return@withController
            }
            val items = tracks.map { buildMediaItem(it) }
            if (!markQueueMutationSubmitted(mutationRevision)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed before the tracks could be queued.")
                return@withController
            }
            val insertIndex = (player.currentMediaItemIndex + 1).coerceIn(0, player.mediaItemCount)
            if (playNext) player.addMediaItems(insertIndex, items) else player.addMediaItems(items)
            invoke.resolve()
        }
    }

    @Command
    fun playQueue(invoke: Invoke) {
        val args = invoke.parseArgs(QueueArgs::class.java)
        if (args.tracks.isEmpty() || args.tracks.size > 10000 || args.startIndex !in args.tracks.indices) {
            invoke.reject("Invalid playlist queue")
            return
        }
        val mutationRevision = beginQueueMutation()
        if (mutationRevision == null) {
            invoke.reject("The playback queue is updating. Please try again.")
            return
        }
        val submitItems: (List<MediaItem>) -> Unit = { items ->
            withController(invoke, onFailure = { cancelQueueMutation(mutationRevision) }) { player ->
                if (!queueMutationIsCurrent(mutationRevision)) {
                    cancelQueueMutation(mutationRevision)
                    invoke.reject("The playback queue changed before the playlist could be opened.")
                    return@withController
                }
                if (!markQueueMutationSubmitted(mutationRevision)) {
                    cancelQueueMutation(mutationRevision)
                    invoke.reject("The playback queue changed before the playlist could be opened.")
                    return@withController
                }
                player.setMediaItems(items, args.startIndex, 0L)
                player.prepare()
                player.play()
                invoke.resolve()
            }
        }
        if (args.tracks.size > 100) {
            artworkExecutor.execute {
                val items = args.tracks.map { buildMediaItem(it) }
                activity.runOnUiThread { submitItems(items) }
            }
        } else {
            submitItems(args.tracks.map { buildMediaItem(it) })
        }
    }

    @Command
    fun updateQueueTrackMetadata(invoke: Invoke) {
        val args = invoke.parseArgs(TrackArgs::class.java)
        if (controller?.isConnected != true && PlaybackService.instance == null) {
            invoke.resolve()
            return
        }
        withController(invoke) { player ->
            if (!player.isCommandAvailable(Player.COMMAND_CHANGE_MEDIA_ITEMS)) {
                invoke.resolve()
                return@withController
            }
            val targetId = args.id?.takeIf { it > 0L }
            for (idx in 0 until player.mediaItemCount) {
                val item = player.getMediaItemAt(idx)
                val itemTrackId = item.mediaMetadata.extras
                    ?.takeIf { it.containsKey(EXTRA_TRACK_ID) }
                    ?.getLong(EXTRA_TRACK_ID)
                    ?.takeIf { it > 0L }
                val matchesUri = item.mediaId == args.uri || item.localConfiguration?.uri?.toString() == args.uri
                val matchesId = targetId != null && itemTrackId == targetId
                if (matchesUri || matchesId) {
                    player.replaceMediaItem(idx, buildMediaItem(args, fallbackTrackId = itemTrackId))
                }
            }
            invoke.resolve()
        }
    }
    @Command fun skipNext(invoke: Invoke) = withController(invoke) { player ->
        if (player.currentMediaItem != null && player.repeatMode == Player.REPEAT_MODE_ONE) {
            player.seekTo(0L)
        } else if (player.hasNextMediaItem()) {
            player.seekToNextMediaItem()
        }
        invoke.resolve()
    }
    @Command fun skipPrevious(invoke: Invoke) = withController(invoke) { player ->
        if (player.currentPosition > 3_000L) {
            player.seekTo(0L)
        } else if (player.hasPreviousMediaItem()) {
            player.seekToPreviousMediaItem()
        }
        invoke.resolve()
    }
    @Command fun state(invoke: Invoke) = withController(invoke) { player ->
        val extras = player.currentMediaItem?.mediaMetadata?.extras
        val trackId = extras?.takeIf { it.containsKey(EXTRA_TRACK_ID) }?.getLong(EXTRA_TRACK_ID)?.takeIf { it > 0L }
        val result = JSObject()
        result.put("hasTrack", player.currentMediaItem != null)
        result.put("trackId", trackId ?: JSONObject.NULL)
        result.put("artworkKey", player.currentMediaItem?.mediaId ?: "")
        result.put("queueRevision", queueRevision)
        result.put("queueUpdating", queueMutationPending)
        result.put("queueCount", player.mediaItemCount)
        result.put("queueIndex", if (player.mediaItemCount == 0) -1 else player.currentMediaItemIndex)
        result.put("title", player.mediaMetadata.title?.toString() ?: "")
        result.put("artist", player.mediaMetadata.artist?.toString() ?: "")
        result.put("playing", player.playWhenReady && player.playbackState != Player.STATE_ENDED && player.playerError == null)
        result.put("repeatMode", when (player.repeatMode) {
            Player.REPEAT_MODE_ALL -> "all"
            Player.REPEAT_MODE_ONE -> "one"
            else -> "off"
        })
        result.put("shuffleEnabled", player.shuffleModeEnabled)
        result.put("hasNext", player.hasNextMediaItem() || (player.currentMediaItem != null && player.repeatMode == Player.REPEAT_MODE_ONE))
        result.put("hasPrevious", player.hasPreviousMediaItem() || player.currentPosition > 3_000L)
        result.put("positionMs", player.currentPosition.coerceAtLeast(0))
        result.put("durationMs", if (player.duration == C.TIME_UNSET) 0 else player.duration.coerceAtLeast(0))
        result.put("sleepTimerActive", SleepTimerManager.active)
        result.put("sleepTimerEndOfTrack", SleepTimerManager.endOfTrack)
        result.put("sleepTimerRemainingMs", SleepTimerManager.remainingMs)
        result.put("error", player.playerError?.message)
        invoke.resolve(result)
        if (!startupGrantCleanupAttempted && PlaybackService.instance?.isSnapshotRestoreComplete == true) {
            startupGrantCleanupAttempted = true
            releaseUnqueuedPersistedFileGrants(player)
        }
        if (!startupFolderGrantCleanupAttempted &&
            PlaybackService.instance?.isSnapshotRestoreComplete == true &&
            folderGrantPreferences.getBoolean(ACTIVE_FOLDER_URIS_INITIALIZED_KEY, false)
        ) {
            startupFolderGrantCleanupAttempted = true
            releaseInactivePersistedTreeGrants()
        }
    }
    private fun parseValidatedAckIds(invoke: Invoke, errorMessage: String): Set<String>? {
        val args = invoke.parseArgs(HistoryAckArgs::class.java)
        if (args.ids.size > 1000 || args.ids.any { it.isBlank() || it.length > 64 }) {
            invoke.reject(errorMessage)
            return null
        }
        return args.ids.toSet()
    }
    @Command fun playbackHistoryEvents(invoke: Invoke) {
        PlaybackHistoryJournal.readPending(activity) { events ->
            val rows = JSArray()
            events.forEach { event ->
                rows.put(JSObject().apply {
                    put("id", event.id)
                    put("uri", event.uri)
                    put("playedAt", event.playedAt)
                })
            }
            val result = JSObject().apply { put("events", rows) }
            activity.runOnUiThread { invoke.resolve(result) }
        }
    }
    @Command fun acknowledgePlaybackHistory(invoke: Invoke) {
        val ids = parseValidatedAckIds(invoke, "Invalid playback history acknowledgment.") ?: return
        PlaybackHistoryJournal.acknowledge(activity, ids) {
            activity.runOnUiThread { invoke.resolve() }
        }
    }
    @Command fun playbackSessionEvents(invoke: Invoke) {
        PlaybackHistoryJournal.readPendingSessions(activity) { events ->
            val rows = JSArray()
            events.forEach { event ->
                rows.put(JSObject().apply {
                    put("id", event.id)
                    put("uri", event.uri)
                    put("trackId", event.trackId ?: JSONObject.NULL)
                    put("startedAt", event.startedAt)
                    put("durationMs", event.durationMs)
                    put("completed", event.completed)
                    put("skipped", event.skipped)
                    put("localHour", event.localHour)
                })
            }
            val result = JSObject().apply { put("events", rows) }
            activity.runOnUiThread { invoke.resolve(result) }
        }
    }
    @Command fun acknowledgePlaybackSessions(invoke: Invoke) {
        val ids = parseValidatedAckIds(invoke, "Invalid playback session acknowledgment.") ?: return
        PlaybackHistoryJournal.acknowledgeSessions(activity, ids) {
            activity.runOnUiThread { invoke.resolve() }
        }
    }
    @Command fun clearPlaybackHistory(invoke: Invoke) {
        PlaybackHistoryJournal.clear(activity.applicationContext) {
            activity.runOnUiThread { invoke.resolve() }
        }
    }
    @Command fun queuePage(invoke: Invoke) = withController(invoke) { player ->
        val args = invoke.parseArgs(QueuePageArgs::class.java)
        if (!player.isCommandAvailable(Player.COMMAND_GET_TIMELINE)) { invoke.reject("The playback queue is unavailable."); return@withController }
        if (queueMutationPending) { invoke.reject("The playback queue is updating. Please refresh shortly."); return@withController }
        if (args.offset < 0 || args.offset > 10000) { invoke.reject("Invalid queue offset."); return@withController }
        if (args.expectedRevision != null && args.expectedRevision != queueRevision) { invoke.reject("The playback queue changed. Please refresh it."); return@withController }
        val count = player.mediaItemCount
        val items = JSArray()
        for (index in args.offset.coerceAtMost(count) until minOf(count, args.offset + 100)) {
            val metadata = player.getMediaItemAt(index).mediaMetadata
            items.put(JSObject().apply { put("index", index); put("title", metadata.title?.toString() ?: "Unknown title"); put("artist", metadata.artist?.toString() ?: "") })
        }
        invoke.resolve(JSObject().apply { put("items", items); put("count", count); put("currentIndex", if (count == 0) -1 else player.currentMediaItemIndex); put("revision", queueRevision) })
    }
    @Command fun selectQueueItem(invoke: Invoke) = withController(invoke) { player ->
        val args = invoke.parseArgs(QueueSelectionArgs::class.java)
        if (queueMutationPending || args.revision != queueRevision || args.index !in 0 until player.mediaItemCount) { invoke.reject("The playback queue changed. Please refresh it."); return@withController }
        if (!player.isCommandAvailable(Player.COMMAND_SEEK_TO_MEDIA_ITEM)) { invoke.reject("This queue item cannot be selected."); return@withController }
        player.seekToDefaultPosition(args.index)
        player.play()
        invoke.resolve()
    }
    @Command fun removeQueueItem(invoke: Invoke) {
        val args = invoke.parseArgs(QueueSelectionArgs::class.java)
        val mutationRevision = beginQueueMutation()
        if (mutationRevision == null) { invoke.reject("The playback queue is updating. Please refresh it."); return }
        withController(invoke, onFailure = { cancelQueueMutation(mutationRevision) }) { player ->
            if (!queueMutationIsCurrent(mutationRevision) || queueRevision != mutationRevision.expectedRevision || args.revision != mutationRevision.expectedRevision || args.index !in 0 until player.mediaItemCount) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed. Please refresh it.")
                return@withController
            }
            if (!player.isCommandAvailable(Player.COMMAND_CHANGE_MEDIA_ITEMS)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue cannot be edited.")
                return@withController
            }
            if (!markQueueMutationSubmitted(mutationRevision)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed. Please refresh it.")
                return@withController
            }
            player.removeMediaItem(args.index)
            invoke.resolve()
        }
    }
    @Command fun moveQueueItem(invoke: Invoke) {
        val args = invoke.parseArgs(QueueMoveArgs::class.java)
        val target = if (args.down) args.index + 1 else args.index - 1
        val mutationRevision = beginQueueMutation()
        if (mutationRevision == null) { invoke.reject("The playback queue is updating. Please refresh it."); return }
        withController(invoke, onFailure = { cancelQueueMutation(mutationRevision) }) { player ->
            if (!queueMutationIsCurrent(mutationRevision) || queueRevision != mutationRevision.expectedRevision || args.revision != mutationRevision.expectedRevision || args.index !in 0 until player.mediaItemCount || target !in 0 until player.mediaItemCount) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed. Please refresh it.")
                return@withController
            }
            if (!player.isCommandAvailable(Player.COMMAND_CHANGE_MEDIA_ITEMS)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue cannot be edited.")
                return@withController
            }
            if (!markQueueMutationSubmitted(mutationRevision)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed. Please refresh it.")
                return@withController
            }
            player.moveMediaItem(args.index, target)
            invoke.resolve()
        }
    }
    @Command fun clearQueue(invoke: Invoke) {
        val args = invoke.parseArgs(QueueRevisionArgs::class.java)
        val mutationRevision = beginQueueMutation()
        if (mutationRevision == null) { invoke.reject("The playback queue is updating. Please refresh it."); return }
        withController(invoke, onFailure = { cancelQueueMutation(mutationRevision) }) { player ->
            if (!queueMutationIsCurrent(mutationRevision) || queueRevision != mutationRevision.expectedRevision || args.revision != mutationRevision.expectedRevision) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed. Please refresh it.")
                return@withController
            }
            if (!player.isCommandAvailable(Player.COMMAND_CHANGE_MEDIA_ITEMS)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue cannot be edited.")
                return@withController
            }
            if (player.mediaItemCount == 0) {
                cancelQueueMutation(mutationRevision)
                invoke.resolve()
                return@withController
            }
            if (!markQueueMutationSubmitted(mutationRevision)) {
                cancelQueueMutation(mutationRevision)
                invoke.reject("The playback queue changed. Please refresh it.")
                return@withController
            }
            player.clearMediaItems()
            invoke.resolve()
        }
    }

    @Command fun artworkPath(invoke: Invoke) {
        val args = invoke.parseArgs(ArtworkArgs::class.java)
        val clampedSize = (args.maxSize ?: 512).coerceIn(96, 1024)
        loadArtworkPath(invoke, args.uri, clampedSize)
    }
    @Command fun currentArtworkPath(invoke: Invoke) = withController(invoke) { player ->
        val uri = player.currentMediaItem?.mediaId?.takeIf { it.startsWith("content://") }
            ?: player.currentMediaItem?.localConfiguration?.uri?.toString()
            ?: ""
        loadArtworkPath(invoke, uri, 512)
    }
    @Command fun artwork(invoke: Invoke) {
        val args = invoke.parseArgs(ArtworkArgs::class.java)
        val clampedSize = (args.maxSize ?: 512).coerceIn(96, 1024)
        loadArtwork(invoke, args.uri, clampedSize)
    }
    @Command fun currentArtwork(invoke: Invoke) = withController(invoke) { player ->
        val uri = player.currentMediaItem?.mediaId?.takeIf { it.startsWith("content://") }
            ?: player.currentMediaItem?.localConfiguration?.uri?.toString()
            ?: ""
        loadArtwork(invoke, uri, 512)
    }
    private fun artworkCacheFile(cacheKey: String): File {
        val dir = File(activity.cacheDir, "artwork-cache")
        if (!dir.exists()) dir.mkdirs()
        val digest = MessageDigest.getInstance("SHA-256").digest(cacheKey.toByteArray(StandardCharsets.UTF_8))
        val hex = digest.joinToString("") { "%02x".format(it) }
        return File(dir, "$hex.jpg")
    }
    private fun pruneArtworkDiskCacheIfNeeded(dir: File) {
        val files = dir.listFiles() ?: return
        var totalBytes = 0L
        for (file in files) totalBytes += file.length()
        if (totalBytes <= 24L * 1024L * 1024L) return
        files.sortBy { it.lastModified() }
        for (file in files) {
            if (totalBytes <= 18L * 1024L * 1024L) break
            val len = file.length()
            if (file.delete()) totalBytes -= len
        }
    }
    private fun evictArtworkForUri(uri: String) {
        val prefix = "$uri|"
        synchronized(artworkCache) {
            for (key in artworkCache.snapshot().keys) {
                if (key == uri || key.startsWith(prefix)) {
                    artworkCache.remove(key)
                }
            }
        }
    }
    private fun resolveArtworkEntry(uri: String, maxSize: Int, onResolved: (ArtworkCacheEntry) -> Unit) {
        if (!uri.startsWith("content://")) {
            onResolved(ArtworkCacheEntry.Missing)
            return
        }
        val cacheKey = "$uri|$maxSize"
        val cached = synchronized(artworkCache) {
            val entry = artworkCache.get(cacheKey)
            if (entry is ArtworkCacheEntry.FilePath && !File(entry.path).isFile) {
                artworkCache.remove(cacheKey)
                null
            } else {
                entry
            }
        }
        if (cached != null) {
            onResolved(cached)
            return
        }
        try {
            artworkExecutor.execute {
                val alreadyCached = synchronized(artworkCache) {
                    val entry = artworkCache.get(cacheKey)
                    if (entry is ArtworkCacheEntry.FilePath && !File(entry.path).isFile) {
                        artworkCache.remove(cacheKey)
                        null
                    } else {
                        entry
                    }
                }
                if (alreadyCached != null) {
                    activity.runOnUiThread { onResolved(alreadyCached) }
                    return@execute
                }
                val diskFile = artworkCacheFile(cacheKey)
                val diskHit = synchronized(artworkDiskLock) {
                    if (diskFile.isFile && diskFile.length() > 0L) {
                        val now = System.currentTimeMillis()
                        if (now - diskFile.lastModified() > 3_600_000L) {
                            try { diskFile.setLastModified(now) } catch (_: Exception) { }
                        }
                        true
                    } else false
                }
                if (diskHit) {
                    val entry = ArtworkCacheEntry.FilePath(diskFile.absolutePath)
                    synchronized(artworkCache) { artworkCache.put(cacheKey, entry) }
                    activity.runOnUiThread { onResolved(entry) }
                    return@execute
                }
                var retriever: MediaMetadataRetriever? = null
                try {
                    retriever = MediaMetadataRetriever()
                    retriever.setDataSource(activity, Uri.parse(uri))
                    val bytes = retriever.embeddedPicture
                    var resolved: ArtworkCacheEntry = ArtworkCacheEntry.Missing
                    if (bytes != null && bytes.size <= 8 * 1024 * 1024) {
                        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
                        BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
                        if (bounds.outWidth > 0 && bounds.outHeight > 0) {
                            var sample = 1
                            while (bounds.outWidth / (sample * 2) >= maxSize || bounds.outHeight / (sample * 2) >= maxSize) sample *= 2
                            val bitmap = BitmapFactory.decodeByteArray(bytes, 0, bytes.size, BitmapFactory.Options().apply { inSampleSize = sample })
                            if (bitmap != null) {
                                val output = ByteArrayOutputStream()
                                val quality = if (maxSize <= 200) 78 else 88
                                bitmap.compress(Bitmap.CompressFormat.JPEG, quality, output)
                                bitmap.recycle()
                                val jpegBytes = output.toByteArray()
                                var wroteFile = false
                                synchronized(artworkDiskLock) {
                                    val atomic = AtomicFile(diskFile)
                                    var stream: java.io.FileOutputStream? = null
                                    try {
                                        stream = atomic.startWrite()
                                        stream.write(jpegBytes)
                                        atomic.finishWrite(stream)
                                        stream = null
                                        wroteFile = true
                                    } catch (_: Exception) {
                                        if (stream != null) try { atomic.failWrite(stream) } catch (_: Exception) { }
                                    }
                                    if (wroteFile && artworkDiskWriteCount.incrementAndGet() % 16 == 0) {
                                        diskFile.parentFile?.let(::pruneArtworkDiskCacheIfNeeded)
                                    }
                                }
                                if (wroteFile) {
                                    resolved = ArtworkCacheEntry.FilePath(diskFile.absolutePath)
                                }
                            }
                        }
                    }
                    synchronized(artworkCache) { artworkCache.put(cacheKey, resolved) }
                    activity.runOnUiThread { onResolved(resolved) }
                } catch (_: Exception) {
                    activity.runOnUiThread { onResolved(ArtworkCacheEntry.Missing) }
                } finally {
                    try { retriever?.release() } catch (_: Exception) { }
                }
            }
        } catch (_: Exception) {
            onResolved(ArtworkCacheEntry.Missing)
        }
    }
    private fun loadArtworkPath(invoke: Invoke, uri: String, maxSize: Int = 512) {
        resolveArtworkEntry(uri, maxSize) { entry ->
            val result = JSObject()
            when (entry) {
                is ArtworkCacheEntry.FilePath -> result.put("path", entry.path)
                ArtworkCacheEntry.Missing -> result.put("path", JSONObject.NULL)
            }
            invoke.resolve(result)
        }
    }
    private fun loadArtwork(invoke: Invoke, uri: String, maxSize: Int = 512) {
        resolveArtworkEntry(uri, maxSize) { entry ->
            when (entry) {
                ArtworkCacheEntry.Missing -> invoke.resolve(JSObject().apply { put("data", null) })
                is ArtworkCacheEntry.FilePath -> {
                    try {
                        artworkExecutor.execute {
                            val bytes = synchronized(artworkDiskLock) {
                                try {
                                    val file = File(entry.path)
                                    if (file.isFile && file.length() > 0L) file.readBytes() else null
                                } catch (_: Exception) {
                                    null
                                }
                            }
                            val data = bytes?.let { "data:image/jpeg;base64," + Base64.encodeToString(it, Base64.NO_WRAP) }
                            activity.runOnUiThread { invoke.resolve(JSObject().apply { put("data", data) }) }
                        }
                    } catch (_: Exception) {
                        invoke.resolve(JSObject().apply { put("data", null) })
                    }
                }
            }
        }
    }

    private fun resolveShareableUri(rawUri: Uri): Uri? {
        if (!DocumentsContract.isDocumentUri(activity, rawUri)) {
            return rawUri
        }
        if (Build.VERSION.SDK_INT >= 29) {
            val mediaUri = try { MediaStore.getMediaUri(activity, rawUri) } catch (_: Exception) { null }
            if (mediaUri != null) return mediaUri
        }
        val shareDir = File(activity.cacheDir, "shared")
        if (!shareDir.exists()) shareDir.mkdirs()
        val cutoff = System.currentTimeMillis() - 3_600_000L
        shareDir.listFiles()?.forEach { stale ->
            if (stale.isFile && stale.lastModified() < cutoff) {
                try { stale.delete() } catch (_: Exception) {}
            }
        }
        var displayName = "audio-${System.currentTimeMillis()}"
        try {
            activity.contentResolver.query(rawUri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (c.moveToFirst()) {
                    val idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (idx >= 0) {
                        val rawName = c.getString(idx)?.trim().orEmpty()
                        if (rawName.isNotEmpty()) {
                            displayName = rawName.replace(Regex("[^A-Za-z0-9._\\- ]"), "_")
                        }
                    }
                }
            }
        } catch (_: Exception) {}
        val outFile = File(shareDir, displayName)
        return try {
            activity.contentResolver.openInputStream(rawUri)?.use { input ->
                outFile.outputStream().use { output -> input.copyTo(output) }
            } ?: return null
            FileProvider.getUriForFile(activity, "${activity.packageName}.fileprovider", outFile)
        } catch (_: Exception) {
            null
        }
    }

    @Command
    fun shareTracks(invoke: Invoke) {
        val args = invoke.parseArgs(ShareTracksArgs::class.java)
        val rawUris = ArrayList<Uri>(args.uris.size)
        for (raw in args.uris) {
            if (raw.length > MAX_URI_LENGTH) continue
            val parsed = Uri.parse(raw)
            if (parsed.scheme == "content") rawUris.add(parsed)
        }
        if (rawUris.isEmpty()) {
            invoke.reject("No shareable device audio files found.")
            return
        }

        Thread({
            try {
                val uriList = ArrayList<Uri>(rawUris.size)
                for (rawUri in rawUris) {
                    resolveShareableUri(rawUri)?.let { uriList.add(it) }
                }
                if (uriList.isEmpty()) {
                    activity.runOnUiThread { invoke.reject("Could not prepare audio file for sharing.") }
                    return@Thread
                }

                val mimeTypes = uriList.mapNotNull { activity.contentResolver.getType(it)?.lowercase(Locale.ROOT) }
                val commonMime = when {
                    mimeTypes.isEmpty() -> "audio/*"
                    mimeTypes.distinct().size == 1 -> mimeTypes.first()
                    mimeTypes.all { it.startsWith("audio/") } -> "audio/*"
                    else -> "*/*"
                }

                val shareTitle = args.title?.takeIf { it.isNotBlank() }
                val clip = ClipData.newUri(activity.contentResolver, shareTitle ?: "Audio", uriList[0])
                for (idx in 1 until uriList.size) {
                    clip.addItem(ClipData.Item(uriList[idx]))
                }

                val sendIntent = if (uriList.size == 1) {
                    Intent(Intent.ACTION_SEND).apply {
                        type = commonMime
                        putExtra(Intent.EXTRA_STREAM, uriList[0])
                        clipData = clip
                        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    }
                } else {
                    Intent(Intent.ACTION_SEND_MULTIPLE).apply {
                        type = commonMime
                        putParcelableArrayListExtra(Intent.EXTRA_STREAM, uriList)
                        clipData = clip
                        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    }
                }

                val chooser = Intent.createChooser(sendIntent, shareTitle).apply {
                    clipData = clip
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                activity.runOnUiThread {
                    try {
                        activity.startActivity(chooser)
                        invoke.resolve()
                    } catch (error: Exception) {
                        invoke.reject("Could not open share sheet: ${error.message ?: "no compatible app"}")
                    }
                }
            } catch (error: Exception) {
                activity.runOnUiThread {
                    invoke.reject("Could not share audio files: ${error.message ?: "operation failed"}")
                }
            }
        }, "MoteShare").start()
    }

    @Command
    fun deleteTrackFile(invoke: Invoke) {
        val args = invoke.parseArgs(DeleteTrackArgs::class.java)
        val parsedUri = Uri.parse(args.uri)
        if (args.uri.length > MAX_URI_LENGTH || parsedUri.scheme != "content") {
            invoke.reject("Only device content audio URIs can be deleted.")
            return
        }

        fun finishDeletionSuccess(extraUri: Uri? = null) {
            val extraStr = extraUri?.toString()
            evictArtworkForUri(args.uri)
            if (extraStr != null && extraStr != args.uri) evictArtworkForUri(extraStr)
            controller?.takeIf { it.isConnected }?.let { player ->
                if (player.isCommandAvailable(Player.COMMAND_CHANGE_MEDIA_ITEMS)) {
                    for (idx in player.mediaItemCount - 1 downTo 0) {
                        val item = player.getMediaItemAt(idx)
                        val itemUri = item.localConfiguration?.uri?.toString()
                        if (item.mediaId == args.uri || itemUri == args.uri ||
                            (extraStr != null && (item.mediaId == extraStr || itemUri == extraStr))
                        ) {
                            player.removeMediaItem(idx)
                        }
                    }
                }
            }
            invoke.resolve(JSObject().apply { put("deleted", true) })
        }

        Thread({
            try {
                var targetUri = parsedUri
                if (DocumentsContract.isDocumentUri(activity, parsedUri)) {
                    val deletedDoc = try {
                        DocumentsContract.deleteDocument(activity.contentResolver, parsedUri)
                    } catch (_: Exception) {
                        false
                    }
                    if (deletedDoc) {
                        activity.runOnUiThread { finishDeletionSuccess() }
                        return@Thread
                    }
                    if (Build.VERSION.SDK_INT >= 29) {
                        val mediaUri = try { MediaStore.getMediaUri(activity, parsedUri) } catch (_: Exception) { null }
                        if (mediaUri != null) targetUri = mediaUri
                    }
                }

                when {
                    Build.VERSION.SDK_INT >= 30 -> deleteMediaStoreApi30(invoke, targetUri) { finishDeletionSuccess(targetUri) }
                    Build.VERSION.SDK_INT == 29 -> deleteMediaStoreApi29(invoke, targetUri) { finishDeletionSuccess(targetUri) }
                    else -> {
                        val rows = activity.contentResolver.delete(targetUri, null, null)
                        activity.runOnUiThread {
                            if (rows > 0) finishDeletionSuccess(targetUri)
                            else invoke.reject("Could not delete audio file from device storage.")
                        }
                    }
                }
            } catch (error: Exception) {
                activity.runOnUiThread {
                    invoke.reject("Could not delete audio file from device storage: ${error.message ?: "operation failed"}")
                }
            }
        }, "MoteTrackDelete").start()
    }

    private fun launchDeleteIntentSender(invoke: Invoke, intentSender: IntentSender, onApproved: () -> Unit) {
        activity.runOnUiThread {
            val host = activity as? MainActivity
            if (host == null) {
                invoke.reject("Track deletion requires an active app window.")
                return@runOnUiThread
            }
            host.launchIntentSenderForResult(intentSender) { approved ->
                activity.runOnUiThread {
                    if (approved) onApproved()
                    else invoke.reject("Track deletion was cancelled.")
                }
            }
        }
    }

    @RequiresApi(Build.VERSION_CODES.R)
    private fun deleteMediaStoreApi30(invoke: Invoke, targetUri: Uri, onDeleted: () -> Unit) {
        val pendingIntent = MediaStore.createDeleteRequest(activity.contentResolver, listOf(targetUri))
        launchDeleteIntentSender(invoke, pendingIntent.intentSender, onDeleted)
    }

    @RequiresApi(Build.VERSION_CODES.Q)
    private fun deleteMediaStoreApi29(invoke: Invoke, targetUri: Uri, onDeleted: () -> Unit) {
        try {
            val rows = activity.contentResolver.delete(targetUri, null, null)
            activity.runOnUiThread {
                if (rows > 0) onDeleted()
                else invoke.reject("Could not delete audio file from device storage.")
            }
        } catch (recoverable: RecoverableSecurityException) {
            launchDeleteIntentSender(invoke, recoverable.userAction.actionIntent.intentSender) {
                Thread({
                    val retriedRows = try { activity.contentResolver.delete(targetUri, null, null) } catch (_: Exception) { 0 }
                    activity.runOnUiThread {
                        if (retriedRows > 0) onDeleted()
                        else invoke.reject("Could not delete audio file from device storage.")
                    }
                }, "MoteTrackDeleteRetry").start()
            }
        }
    }

    @Command fun toggle(invoke: Invoke) = withController(invoke) { player ->
        if (player.playbackState == Player.STATE_ENDED) {
            player.seekTo(0)
            player.play()
        } else if (player.playWhenReady) player.pause() else player.play()
        invoke.resolve()
    }
    @Command fun setRepeatMode(invoke: Invoke) = withController(invoke) { player ->
        val args = invoke.parseArgs(RepeatModeArgs::class.java)
        if (!player.isCommandAvailable(Player.COMMAND_SET_REPEAT_MODE)) { invoke.reject("Repeat mode cannot be changed right now."); return@withController }
        player.repeatMode = when (args.mode) {
            "off" -> Player.REPEAT_MODE_OFF
            "all" -> Player.REPEAT_MODE_ALL
            "one" -> Player.REPEAT_MODE_ONE
            else -> { invoke.reject("Invalid repeat mode."); return@withController }
        }
        invoke.resolve()
    }
    @Command fun setShuffle(invoke: Invoke) = withController(invoke) { player ->
        val args = invoke.parseArgs(ShuffleArgs::class.java)
        if (!player.isCommandAvailable(Player.COMMAND_SET_SHUFFLE_MODE)) { invoke.reject("Shuffle cannot be changed right now."); return@withController }
        player.shuffleModeEnabled = args.enabled
        invoke.resolve()
    }
    @Command fun seek(invoke: Invoke) = withController(invoke) { player ->
        val args = invoke.parseArgs(SeekArgs::class.java)
        player.seekTo(args.positionMs.coerceAtLeast(0)); invoke.resolve()
    }
    @Command fun setSleepTimer(invoke: Invoke) {
        val args = invoke.parseArgs(SleepTimerArgs::class.java)
        if (args.endOfTrack) {
            SleepTimerManager.startEndOfTrack()
            invoke.resolve()
        } else {
            val minutes = args.minutes
            if (minutes == null || minutes <= 0 || minutes > 720) {
                invoke.reject("Sleep timer duration must be between 1 and 720 minutes.")
                return
            }
            SleepTimerManager.startTimer(minutes)
            invoke.resolve()
        }
    }
    @Command fun cancelSleepTimer(invoke: Invoke) {
        SleepTimerManager.cancel()
        invoke.resolve()
    }
    @Command fun minimizeApp(invoke: Invoke) {
        activity.runOnUiThread {
            activity.moveTaskToBack(true)
            invoke.resolve()
        }
    }
    @Command fun setEqualizer(invoke: Invoke) {
        val args = invoke.parseArgs(EqualizerArgs::class.java)
        if (args.bandsDb.size != 5 || args.bandsDb.any { !it.isFinite() || it < -12.0 || it > 12.0 }) {
            invoke.reject("Equalizer requires five gains between -12 and +12 dB.")
            return
        }
        val gains = FloatArray(5) { args.bandsDb[it].toFloat() }
        val service = PlaybackService.instance
        if (service != null && !service.updateEqualizer(args.enabled, gains)) {
            invoke.reject("This device could not apply its audio equalizer.")
            return
        }
        activity.getSharedPreferences("mote-audio-lab", Activity.MODE_PRIVATE).edit()
            .putBoolean("enabled", args.enabled)
            .putString("bands-db", args.bandsDb.joinToString(","))
            .apply()
        invoke.resolve()
    }
    override fun onDestroy(activity: AppCompatActivity) { queueHandler.removeCallbacksAndMessages(null); artworkExecutor.shutdownNow(); synchronized(artworkCache) { artworkCache.evictAll() }; controller?.removeListener(queueListener); connection?.let { MediaController.releaseFuture(it) }; connection = null; controller = null; super.onDestroy(activity) }
}









