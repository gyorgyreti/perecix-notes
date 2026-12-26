package hu.perecix.notes.mobile

import android.content.Context
import android.content.res.Configuration
import org.json.JSONObject
import java.util.Locale

/**
 * Access to the program library (Rust): the notes, the settings and the sync live there. This way the widget and the
 * background work see the same as the app, even if the app is not open. Its pair: `src/mobile/native.rs`.
 */
internal object Core {
    init {
        System.loadLibrary("perecix_notes_lib")
    }

    /** Needed before every other call; it can be called several times. */
    fun ready(ctx: Context): Core {
        open(ctx.dataDir.absolutePath, if (Locale.getDefault().language == "hu") "hu" else "en")
        return this
    }

    private external fun open(dir: String, lang: String)
    external fun surfaces(): String
    external fun finish(id: String)
    external fun unpin(id: String)

    /** A new note with a text shared by another app; its identifier. */
    external fun share(text: String): String

    /** A whole sync; true if it has to be retried later. */
    external fun sync(): Boolean
    external fun foreground(on: Boolean)
}

internal class Note(o: JSONObject) {
    val id: String = o.getString("id")
    val text: String = o.getString("text").trim()
    val color: String = o.getString("color")
    val fontSize: Int = o.getInt("font_size")
    val pinned: Boolean = o.getBoolean("pinned")

    /** Since when its reminder speaks. */
    val due: Long? = if (o.isNull("due")) null else o.getLong("due")
}

/** What the widgets and the notifications show, in one snapshot. */
internal class State private constructor(ctx: Context, o: JSONObject) {
    private val texts = o.getJSONObject("texts")
    val signedIn: Boolean = o.getBoolean("signed_in")
    val handwriting: Boolean = o.getBoolean("handwriting")
    val dark: Boolean = when (o.getString("theme")) {
        "dark" -> true
        "light" -> false
        else -> ctx.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
    }

    /** When the next reminder speaks. */
    val alarm: Long? = if (o.isNull("alarm")) null else o.getLong("alarm")
    val notes: List<Note> = o.getJSONArray("notes").let { a -> (0 until a.length()).map { Note(a.getJSONObject(it)) } }

    fun text(key: String): String = texts.optString(key)
    fun label(n: Note): String = n.text.ifEmpty { text("untitled") }

    companion object {
        fun read(ctx: Context) = State(ctx, JSONObject(Core.ready(ctx).surfaces()))
    }
}
