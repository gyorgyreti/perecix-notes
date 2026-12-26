package hu.perecix.notes.mobile

import android.app.Activity
import android.content.Intent
import android.os.Bundle

/** Another app shares a text: it becomes a note, and the app opens on it. */
class ShareActivity : Activity() {
    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        val text = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString()?.trim().orEmpty()
        // A browser gives the page's title apart from its address.
        val subject = intent.getStringExtra(Intent.EXTRA_SUBJECT)?.trim().orEmpty()
        val note = if (subject.isEmpty() || text.contains(subject)) text else "$subject\n$text".trim()
        if (intent.action == Intent.ACTION_SEND && note.isNotEmpty()) {
            val id = Core.ready(this).share(note.take(MAX))
            val app = applicationContext
            Thread {
                val state = State.read(app)
                Surfaces.refresh(app)
                if (state.signedIn) SyncWorker.soon(app)
            }.start()
            startActivity(Surfaces.openIntent(this, "note/$id"))
        }
        finish()
    }

    private companion object {
        const val MAX = 100_000
    }
}
