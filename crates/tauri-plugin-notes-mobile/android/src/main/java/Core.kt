package hu.perecix.notes.mobile

import android.content.Context
import android.content.res.Configuration
import org.json.JSONObject
import java.util.Locale

/**
 * A programkönyvtár (Rust) elérése: a cetlik, a beállítások és a szinkron ott él. A widget és a háttérmunka
 * így ugyanazt látja, mint az app, akkor is, ha az app nincs megnyitva. A párja: `src/mobile/native.rs`.
 */
internal object Core {
    init {
        System.loadLibrary("perecix_notes_lib")
    }

    /** Minden más hívás előtt kell; többször is hívható. */
    fun ready(ctx: Context): Core {
        open(ctx.dataDir.absolutePath, if (Locale.getDefault().language == "hu") "hu" else "en")
        return this
    }

    private external fun open(dir: String, lang: String)
    external fun surfaces(): String
    external fun finish(id: String)
    external fun unpin(id: String)

    /** Egy teljes szinkron; igaz, ha később újra kell próbálni. */
    external fun sync(): Boolean
    external fun foreground(on: Boolean)
}

internal class Note(o: JSONObject) {
    val id: String = o.getString("id")
    val text: String = o.getString("text").trim()
    val color: String = o.getString("color")
    val fontSize: Int = o.getInt("font_size")
    val pinned: Boolean = o.getBoolean("pinned")
}

/** Amit a widgetek és az értesítések mutatnak, egy pillanatfelvételben. */
internal class State private constructor(ctx: Context, o: JSONObject) {
    private val texts = o.getJSONObject("texts")
    val signedIn: Boolean = o.getBoolean("signed_in")
    val handwriting: Boolean = o.getBoolean("handwriting")
    val dark: Boolean = when (o.getString("theme")) {
        "dark" -> true
        "light" -> false
        else -> ctx.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
    }
    val notes: List<Note> = o.getJSONArray("notes").let { a -> (0 until a.length()).map { Note(a.getJSONObject(it)) } }

    fun text(key: String): String = texts.optString(key)
    fun label(n: Note): String = n.text.ifEmpty { text("untitled") }

    companion object {
        fun read(ctx: Context) = State(ctx, JSONObject(Core.ready(ctx).surfaces()))
    }
}
