package app.mote.player

import android.content.Context
import android.util.AtomicFile
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.nio.charset.StandardCharsets
import java.util.UUID
import java.util.concurrent.Executors

internal data class PendingPlaybackEvent(val id: String, val uri: String, val playedAt: Long)

internal data class PendingSessionEvent(
    val id: String,
    val uri: String,
    val trackId: Long?,
    val startedAt: Long,
    val durationMs: Long,
    val completed: Boolean,
    val skipped: Boolean,
    val localHour: Int,
)

/** Durable native outbox; Rust imports events into SQLite before acknowledging IDs. */
internal object PlaybackHistoryJournal {
    private data class JournalData(
        val events: MutableList<PendingPlaybackEvent> = mutableListOf(),
        val sessions: MutableList<PendingSessionEvent> = mutableListOf(),
    )

    private val worker = Executors.newSingleThreadExecutor { runnable ->
        Thread(runnable, "mote-playback-history").apply { isDaemon = true }
    }

    fun append(context: Context, uri: String, playedAt: Long = System.currentTimeMillis()) {
        if (!uri.startsWith("content://") || uri.length > MAX_URI_LENGTH || playedAt < 0) return
        val event = PendingPlaybackEvent(UUID.randomUUID().toString(), uri, playedAt)
        worker.execute {
            val journal = read(context)
            journal.events.add(event)
            while (journal.events.size > MAX_EVENTS) journal.events.removeAt(0)
            write(context, journal)
        }
    }

    fun readPending(context: Context, onRead: (List<PendingPlaybackEvent>) -> Unit) {
        worker.execute { onRead(read(context).events.toList()) }
    }

    fun acknowledge(context: Context, ids: Set<String>, onComplete: () -> Unit) {
        worker.execute {
            val journal = read(context)
            if (journal.events.removeAll { it.id in ids }) write(context, journal)
            onComplete()
        }
    }

    fun appendSession(
        context: Context,
        uri: String,
        trackId: Long?,
        startedAt: Long,
        durationMs: Long,
        completed: Boolean,
        skipped: Boolean,
        localHour: Int,
        sessionId: String = UUID.randomUUID().toString(),
    ) {
        if (
            sessionId.length !in 1..MAX_ID_LENGTH ||
            !uri.startsWith("content://") ||
            uri.length > MAX_URI_LENGTH ||
            startedAt < 0L ||
            durationMs < 0L ||
            localHour !in 0..23
        ) {
            return
        }
        val session = PendingSessionEvent(
            id = sessionId,
            uri = uri,
            trackId = trackId,
            startedAt = startedAt,
            durationMs = durationMs,
            completed = completed,
            skipped = skipped,
            localHour = localHour,
        )
        worker.execute {
            val journal = read(context)
            journal.sessions.add(session)
            while (journal.sessions.size > MAX_EVENTS) journal.sessions.removeAt(0)
            write(context, journal)
        }
    }

    fun readPendingSessions(context: Context, onRead: (List<PendingSessionEvent>) -> Unit) {
        worker.execute { onRead(read(context).sessions.toList()) }
    }

    fun acknowledgeSessions(context: Context, ids: Set<String>, onComplete: () -> Unit) {
        worker.execute {
            val journal = read(context)
            if (journal.sessions.removeAll { it.id in ids }) write(context, journal)
            onComplete()
        }
    }

    fun clear(context: Context, onComplete: () -> Unit) {
        worker.execute {
            AtomicFile(File(context.applicationContext.filesDir, FILE_NAME)).delete()
            onComplete()
        }
    }

    private fun read(context: Context): JournalData {
        val base = File(context.applicationContext.filesDir, FILE_NAME)
        val file = AtomicFile(base)
        if (base.length() > MAX_FILE_BYTES) {
            file.delete()
            return JournalData()
        }
        return try {
            val root = file.openRead().use { input ->
                JSONObject(input.readBytes().toString(StandardCharsets.UTF_8))
            }
            val version = root.optInt("version", 0)
            if (version != 1 && version != JOURNAL_VERSION) {
                file.delete()
                return JournalData()
            }
            val events = parseEvents(root.optJSONArray("events"))
            val sessions = if (version >= 2) parseSessions(root.optJSONArray("sessions")) else mutableListOf()
            JournalData(events, sessions)
        } catch (_: Exception) {
            file.delete()
            JournalData()
        }
    }

    private fun parseEvents(rows: JSONArray?): MutableList<PendingPlaybackEvent> {
        if (rows == null) return mutableListOf()
        return buildList {
            for (index in 0 until rows.length()) {
                val row = rows.optJSONObject(index) ?: continue
                val id = row.optString("id")
                val uri = row.optString("uri")
                val playedAt = row.optLong("playedAt", -1)
                if (id.length in 1..MAX_ID_LENGTH && uri.startsWith("content://") && uri.length <= MAX_URI_LENGTH && playedAt >= 0) {
                    add(PendingPlaybackEvent(id, uri, playedAt))
                }
            }
        }.takeLast(MAX_EVENTS).toMutableList()
    }

    private fun parseSessions(rows: JSONArray?): MutableList<PendingSessionEvent> {
        if (rows == null) return mutableListOf()
        return buildList {
            for (index in 0 until rows.length()) {
                val row = rows.optJSONObject(index) ?: continue
                val id = row.optString("id")
                val uri = row.optString("uri")
                val trackId = when (val rawTrackId = row.opt("trackId")) {
                    is Long -> rawTrackId
                    is Int -> rawTrackId.toLong()
                    else -> null
                }
                val startedAt = row.optLong("startedAt", -1L)
                val durationMs = row.optLong("durationMs", -1L)
                val completed = row.optBoolean("completed", false)
                val skipped = row.optBoolean("skipped", false)
                val localHour = row.optInt("localHour", -1)
                if (
                    id.length in 1..MAX_ID_LENGTH &&
                    uri.startsWith("content://") &&
                    uri.length <= MAX_URI_LENGTH &&
                    startedAt >= 0L &&
                    durationMs >= 0L &&
                    localHour in 0..23
                ) {
                    add(PendingSessionEvent(id, uri, trackId, startedAt, durationMs, completed, skipped, localHour))
                }
            }
        }.takeLast(MAX_EVENTS).toMutableList()
    }

    private fun write(context: Context, journal: JournalData) {
        val file = AtomicFile(File(context.applicationContext.filesDir, FILE_NAME))
        if (journal.events.isEmpty() && journal.sessions.isEmpty()) {
            file.delete()
            return
        }
        val eventRows = JSONArray()
        journal.events.takeLast(MAX_EVENTS).forEach { event ->
            eventRows.put(JSONObject().put("id", event.id).put("uri", event.uri).put("playedAt", event.playedAt))
        }
        val sessionRows = JSONArray()
        journal.sessions.takeLast(MAX_EVENTS).forEach { session ->
            sessionRows.put(
                JSONObject()
                    .put("id", session.id)
                    .put("uri", session.uri)
                    .put("trackId", session.trackId ?: JSONObject.NULL)
                    .put("startedAt", session.startedAt)
                    .put("durationMs", session.durationMs)
                    .put("completed", session.completed)
                    .put("skipped", session.skipped)
                    .put("localHour", session.localHour)
            )
        }
        val encoded = JSONObject()
            .put("version", JOURNAL_VERSION)
            .put("events", eventRows)
            .put("sessions", sessionRows)
            .toString()
        val bytes = encoded.toByteArray(StandardCharsets.UTF_8)
        if (bytes.size > MAX_FILE_BYTES) {
            file.delete()
            return
        }

        var stream: FileOutputStream? = null
        try {
            stream = file.startWrite()
            stream.write(bytes)
            stream.fd.sync()
            file.finishWrite(stream)
            stream = null
        } catch (_: Exception) {
            if (stream != null) {
                try { file.failWrite(stream) } catch (_: Exception) { file.delete() }
            } else file.delete()
        }
    }

    private const val FILE_NAME = "playback-history-outbox.json"
    private const val JOURNAL_VERSION = 2
    private const val MAX_EVENTS = 1000
    private const val MAX_ID_LENGTH = 64
    private const val MAX_URI_LENGTH = 4096
    private const val MAX_FILE_BYTES = 16 * 1024 * 1024
}
