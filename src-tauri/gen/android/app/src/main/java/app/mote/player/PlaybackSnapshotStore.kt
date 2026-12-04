package app.mote.player

import android.content.Context
import android.net.Uri
import android.os.Bundle
import android.util.AtomicFile
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.nio.charset.StandardCharsets
import java.util.concurrent.Executors

internal data class PlaybackSnapshot(
    val items: List<MediaItem>,
    val currentIndex: Int,
    val positionMs: Long,
    val repeatMode: Int,
    val shuffleEnabled: Boolean,
)

internal class PlaybackSnapshotStore(context: Context) {
    private data class StoredTrack(
        val mediaId: String,
        val uri: String,
        val title: String,
        val artist: String,
        val album: String,
        val trackId: Long?,
    )
    private data class StoredQueue(val items: List<StoredTrack>, val currentIndex: Int, val positionMs: Long, val repeatMode: Int, val shuffleEnabled: Boolean)

    private val baseFile = File(context.filesDir, "playback-queue.json")
    private val atomicFile = AtomicFile(baseFile)
    private val stateBaseFile = File(context.filesDir, "playback-state.json")
    private val stateAtomicFile = AtomicFile(stateBaseFile)
    private var lastPersistedQueueHash: String? = null
    private val writer = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "mote-playback-snapshot").apply { isDaemon = true }
    }

    fun loadAsync(onLoaded: (PlaybackSnapshot?) -> Unit) {
        writer.execute { onLoaded(load()) }
    }

    private fun computeQueueHash(items: List<StoredTrack>): String {
        var hash = -3750763034362895579L // FNV-1a 64-bit offset basis
        for (item in items) {
            for (field in arrayOf(item.uri, item.title, item.artist, item.album)) {
                for (ch in field) {
                    hash = (hash xor ch.code.toLong()) * 1099511628211L
                }
                hash = (hash xor 0x1FL) * 1099511628211L
            }
            hash = (hash xor (item.trackId ?: 0L)) * 1099511628211L
        }
        return java.lang.Long.toUnsignedString(hash, 16) + ":" + items.size
    }

    private fun load(): PlaybackSnapshot? {
        if (baseFile.length() > MAX_SNAPSHOT_BYTES) return discardAndReturnEmpty()
        return try {
            val root = atomicFile.openRead().use { input ->
                JSONObject(input.readBytes().toString(StandardCharsets.UTF_8))
            }
            val version = root.optInt("version", 0)
            if (version != 1 && version != SNAPSHOT_VERSION) return discardAndReturnEmpty()
            val storedItems = root.optJSONArray("items") ?: return discardAndReturnEmpty()
            if (storedItems.length() == 0 || storedItems.length() > MAX_QUEUE_ITEMS) return discardAndReturnEmpty()

            val items = ArrayList<MediaItem>(storedItems.length())
            val storedTracks = ArrayList<StoredTrack>(storedItems.length())
            for (index in 0 until storedItems.length()) {
                val stored = storedItems.optJSONObject(index) ?: return discardAndReturnEmpty()
                val uriText = stored.optString("uri").takeIf { it.isNotBlank() } ?: return discardAndReturnEmpty()
                val uri = Uri.parse(uriText)
                if (uri.scheme != "content") return discardAndReturnEmpty()
                val mediaId = stored.optString("mediaId", uriText).ifBlank { uriText }
                val title = stored.optString("title")
                val artist = stored.optString("artist")
                val album = stored.optString("album")
                val trackId = if (stored.has("trackId") && !stored.isNull("trackId")) {
                    when (val rawTrackId = stored.opt("trackId")) {
                        is Long -> rawTrackId
                        is Int -> rawTrackId.toLong()
                        else -> null
                    }
                } else null
                val metadataBuilder = MediaMetadata.Builder()
                    .setTitle(title.takeIf { it.isNotBlank() })
                    .setArtist(artist.takeIf { it.isNotBlank() })
                    .setAlbumTitle(album.takeIf { it.isNotBlank() })
                if (trackId != null) {
                    metadataBuilder.setExtras(Bundle().apply { putLong(EXTRA_TRACK_ID, trackId) })
                }
                val metadata = metadataBuilder.build()
                items.add(MediaItem.Builder().setMediaId(mediaId).setUri(uri).setMediaMetadata(metadata).build())
                storedTracks.add(StoredTrack(mediaId, uriText, title, artist, album, trackId))
            }

            val queueHash = root.optString("queueHash").takeIf { it.isNotBlank() } ?: computeQueueHash(storedTracks)
            lastPersistedQueueHash = if (version == SNAPSHOT_VERSION) queueHash else null

            var stateSource = root
            if (version == SNAPSHOT_VERSION && stateBaseFile.isFile && stateBaseFile.length() in 1..4096) {
                try {
                    val stateRoot = stateAtomicFile.openRead().use { input ->
                        JSONObject(input.readBytes().toString(StandardCharsets.UTF_8))
                    }
                    if (stateRoot.optInt("version", 0) == SNAPSHOT_VERSION && stateRoot.optString("queueHash") == queueHash) {
                        stateSource = stateRoot
                    }
                } catch (_: Exception) {
                    // Fall back to embedded/default state if playback-state.json is unreadable.
                }
            }

            val currentIndex = stateSource.optInt("currentIndex", 0).coerceIn(items.indices)
            val repeatMode = stateSource.optInt("repeatMode", Player.REPEAT_MODE_OFF).takeIf {
                it == Player.REPEAT_MODE_OFF || it == Player.REPEAT_MODE_ONE || it == Player.REPEAT_MODE_ALL
            } ?: Player.REPEAT_MODE_OFF
            PlaybackSnapshot(
                items = items,
                currentIndex = currentIndex,
                positionMs = stateSource.optLong("positionMs", 0).coerceAtLeast(0),
                repeatMode = repeatMode,
                shuffleEnabled = stateSource.optBoolean("shuffleEnabled", false),
            )
        } catch (_: Exception) {
            discardAndReturnEmpty()
        }
    }

    private fun writeAtomic(target: AtomicFile, payload: String, syncFd: Boolean): Boolean {
        var stream: FileOutputStream? = null
        return try {
            stream = target.startWrite()
            stream.write(payload.toByteArray(StandardCharsets.UTF_8))
            if (syncFd) stream.fd.sync()
            target.finishWrite(stream)
            stream = null
            true
        } catch (_: Exception) {
            if (stream != null) {
                try { target.failWrite(stream) } catch (_: Exception) { target.delete() }
            } else target.delete()
            false
        }
    }

    fun save(player: Player, onComplete: ((Boolean) -> Unit)? = null) {
        val snapshot = capture(player)
        try {
            writer.execute {
                var persisted = false
                try {
                    if (snapshot == null) {
                        atomicFile.delete()
                        stateAtomicFile.delete()
                        lastPersistedQueueHash = null
                        persisted = true
                    } else {
                        val queueHash = computeQueueHash(snapshot.items)
                        var queueOk = true
                        if (queueHash != lastPersistedQueueHash || !baseFile.isFile) {
                            val encodedQueue = encodeQueue(snapshot.items, queueHash)
                            if (encodedQueue == null) {
                                atomicFile.delete()
                                stateAtomicFile.delete()
                                lastPersistedQueueHash = null
                                queueOk = false
                            } else {
                                queueOk = writeAtomic(atomicFile, encodedQueue, syncFd = true)
                                if (queueOk) lastPersistedQueueHash = queueHash
                            }
                        }
                        if (queueOk) {
                            val encodedState = JSONObject()
                                .put("version", SNAPSHOT_VERSION)
                                .put("queueHash", queueHash)
                                .put("currentIndex", snapshot.currentIndex)
                                .put("positionMs", snapshot.positionMs)
                                .put("repeatMode", snapshot.repeatMode)
                                .put("shuffleEnabled", snapshot.shuffleEnabled)
                                .toString()
                            persisted = writeAtomic(stateAtomicFile, encodedState, syncFd = false)
                        }
                    }
                } finally {
                    onComplete?.invoke(persisted)
                }
            }
        } catch (_: Exception) {
            onComplete?.invoke(false)
        }
    }

    fun close() {
        writer.shutdown()
    }

    private fun capture(player: Player): StoredQueue? {
        val count = player.mediaItemCount
        val currentIndex = player.currentMediaItemIndex
        if (count == 0 || count > MAX_QUEUE_ITEMS || currentIndex !in 0 until count) return null

        val items = ArrayList<StoredTrack>(count)
        for (index in 0 until count) {
            val item = player.getMediaItemAt(index)
            val uri = item.localConfiguration?.uri?.toString()?.takeIf { it.startsWith("content://") } ?: return null
            if (uri.length > MAX_URI_LENGTH) return null
            if (item.mediaId.length > MAX_URI_LENGTH) return null
            val metadata = item.mediaMetadata
            val trackId = metadata.extras?.takeIf { it.containsKey(EXTRA_TRACK_ID) }?.getLong(EXTRA_TRACK_ID)
            items.add(StoredTrack(
                mediaId = item.mediaId,
                uri = uri,
                title = metadata.title?.toString()?.take(MAX_TEXT_LENGTH) ?: "",
                artist = metadata.artist?.toString()?.take(MAX_TEXT_LENGTH) ?: "",
                album = metadata.albumTitle?.toString()?.take(MAX_TEXT_LENGTH) ?: "",
                trackId = trackId,
            ))
        }
        return StoredQueue(items, currentIndex, player.currentPosition.coerceAtLeast(0), player.repeatMode, player.shuffleModeEnabled)
    }

    private fun encodeQueue(items: List<StoredTrack>, queueHash: String): String? {
        val output = StringBuilder("{\"version\":$SNAPSHOT_VERSION,\"queueHash\":${JSONObject.quote(queueHash)},\"items\":[")
        var encodedBytes = output.toString().toByteArray(StandardCharsets.UTF_8).size
        for ((index, item) in items.withIndex()) {
            val rowJson = JSONObject()
                .put("mediaId", item.mediaId)
                .put("uri", item.uri)
                .put("title", item.title)
                .put("artist", item.artist)
                .put("album", item.album)
            if (item.trackId != null) rowJson.put("trackId", item.trackId)
            val row = rowJson.toString()
            val rowBytes = row.toByteArray(StandardCharsets.UTF_8).size + if (index == 0) 0 else 1
            if (encodedBytes + rowBytes + 2 > MAX_SNAPSHOT_BYTES) return null
            if (index > 0) output.append(',')
            output.append(row)
            encodedBytes += rowBytes
        }
        output.append("]}")
        return output.toString()
    }

    private fun discardAndReturnEmpty(): PlaybackSnapshot? {
        atomicFile.delete()
        stateAtomicFile.delete()
        lastPersistedQueueHash = null
        return null
    }

    private companion object {
        const val SNAPSHOT_VERSION = 2
        const val EXTRA_TRACK_ID = "mote_track_id"
        const val MAX_QUEUE_ITEMS = 10000
        const val MAX_URI_LENGTH = 4096
        const val MAX_TEXT_LENGTH = 1024
        const val MAX_SNAPSHOT_BYTES = 8 * 1024 * 1024
    }
}
