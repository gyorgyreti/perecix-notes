package hu.perecix.notes.mobile

import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.Log
import android.widget.RemoteViews
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat

/** Every place outside the app where a note is shown: the widgets, the "Keep in front" notifications and the reminders. */
internal object Surfaces {
    private const val CHANNEL = "front"
    private const val TAG = "note"

    /** The screen the app is to show, until it asks for it. The system may have stopped the app, and gives its old window
     * back then: what came with the intent would get lost on the way. */
    @Volatile
    var route: String? = null

    fun refresh(ctx: Context) {
        val state = State.read(ctx)
        NoteWidget.update(ctx, state)
        ListWidget.update(ctx, state)
        notifications(ctx, state)
        Reminders.update(ctx, state)
        // Without widgets too: a reminder set on the computer has to get here in time.
        SyncWorker.schedule(ctx, state.signedIn)
    }

    /** Opens the app on a screen: `note/<identifier>`, `note/<identifier>/later` (when should it speak again), `new` or empty (board). */
    fun show(from: Activity, to: String) {
        route = to
        from.startActivity(
            (from.packageManager.getLaunchIntentForPackage(from.packageName) ?: Intent())
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP),
        )
    }

    /** The same for the widgets and the notifications. */
    fun open(ctx: Context, route: String): PendingIntent {
        val i = Intent(ctx, OpenActivity::class.java).setData(Uri.parse("perecix-notes:$route")).putExtra("route", route)
        return PendingIntent.getActivity(ctx, 0, i, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    }

    private fun notifications(ctx: Context, state: State) {
        val nm = NotificationManagerCompat.from(ctx)
        val pinned = state.notes.filter { it.pinned }
        val system = ctx.getSystemService(NotificationManager::class.java)
        for (n in system.activeNotifications) {
            if (n.tag == TAG && pinned.none { it.id.hashCode() == n.id }) nm.cancel(TAG, n.id)
        }
        if (pinned.isEmpty() || !nm.areNotificationsEnabled()) return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            system.createNotificationChannel(NotificationChannel(CHANNEL, state.text("kept"), NotificationManager.IMPORTANCE_LOW).apply { setShowBadge(false) })
        }
        val paper = Paper(ctx, state)
        val width = (ctx.resources.displayMetrics.widthPixels / ctx.resources.displayMetrics.density).toInt().coerceIn(200, 420) - 70
        for (n in pinned) {
            val small = RemoteViews(ctx.packageName, R.layout.pinned).apply { setImageViewBitmap(R.id.paper, paper.row(state.label(n).replace('\n', ' '), n.color, width, 44, 0, 20f)) }
            val big = RemoteViews(ctx.packageName, R.layout.pinned).apply { setImageViewBitmap(R.id.paper, paper.row(state.label(n), n.color, width, 116, 0, 24f)) }
            for (v in listOf(small, big)) v.setContentDescription(R.id.paper, state.label(n))
            val b = NotificationCompat.Builder(ctx, CHANNEL)
                .setSmallIcon(R.drawable.ic_mark)
                .setColor(0xFF4E7364.toInt())
                .setSubText(state.text("kept"))
                .setContentText(state.label(n))
                .setCustomContentView(small)
                .setCustomBigContentView(big)
                .setStyle(NotificationCompat.DecoratedCustomViewStyle())
                .setVisibility(NotificationCompat.VISIBILITY_PUBLIC) // shown on request, so it can be read on the lock screen too
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setSilent(true)
                .setShowWhen(false)
                .setGroup(n.id) // several pinned notes should not slide into one row
                .setContentIntent(open(ctx, "note/${n.id}"))
                .setDeleteIntent(ActionReceiver.intent(ctx, ActionReceiver.UNPIN, n.id))
                .addAction(R.drawable.ic_tick, state.text("done"), ActionReceiver.intent(ctx, ActionReceiver.FINISH, n.id))
                .addAction(0, state.text("take_down"), ActionReceiver.intent(ctx, ActionReceiver.UNPIN, n.id))
            try {
                nm.notify(TAG, n.id.hashCode(), b.build())
            } catch (e: SecurityException) {
                Log.w("PerecixNotes", "no permission for notifications", e)
            }
        }
    }
}

/** The invisible step between a widget or a notification and the app. */
class OpenActivity : Activity() {
    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        Surfaces.show(this, intent.getStringExtra("route").orEmpty())
        finish()
    }
}

/** Work outside the main thread, while the system keeps the receiver alive (about 10 seconds at most). */
internal fun BroadcastReceiver.offMain(work: () -> Unit) {
    val pending = goAsync()
    Thread {
        try {
            work()
        } catch (e: Throwable) {
            Log.e("PerecixNotes", "background work", e)
        } finally {
            pending.finish()
        }
    }.start()
}

/** The ✓ on the widget, "Done" and "Take down" on the notification. */
class ActionReceiver : BroadcastReceiver() {
    override fun onReceive(ctx: Context, intent: Intent) {
        val id = intent.getStringExtra("id") ?: return
        if (intent.action == PLACED) {
            val widget = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, 0)
            if (widget != 0) NoteWidget.choose(ctx, widget, id)
            return offMain { Surfaces.refresh(ctx) }
        }
        offMain { act(ctx, intent.action, id) }
    }

    companion object {
        const val FINISH = "hu.perecix.notes.FINISH"
        const val UNPIN = "hu.perecix.notes.UNPIN"

        private const val PLACED = "hu.perecix.notes.PLACED"

        internal fun act(ctx: Context, action: String?, id: String) {
            val core = Core.ready(ctx)
            when (action) {
                FINISH -> core.finish(id)
                UNPIN -> core.unpin(id)
                else -> return
            }
            Surfaces.refresh(ctx)
            if (action == FINISH) SyncWorker.soon(ctx)
        }

        /** A widget placed from the app has its place: the system adds the widget's number to this, so it can be changed. */
        internal fun placed(ctx: Context, note: String): PendingIntent {
            val i = Intent(ctx, ActionReceiver::class.java).setAction(PLACED).setData(Uri.parse("perecix-notes:$note")).putExtra("id", note)
            return PendingIntent.getBroadcast(ctx, 0, i, PendingIntent.FLAG_UPDATE_CURRENT or if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0)
        }

        internal fun intent(ctx: Context, action: String, id: String): PendingIntent {
            val i = Intent(ctx, ActionReceiver::class.java).setAction(action).setData(Uri.parse("perecix-notes:$id")).putExtra("id", id)
            return PendingIntent.getBroadcast(ctx, 0, i, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        }
    }
}

/** After a restart and an update the notifications have to be shown again, and Android has forgotten the alarm too. If the
 * clock or the time zone changes, the alarm moves with it. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(ctx: Context, intent: Intent) {
        when (intent.action) {
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED -> offMain {
                Reminders.forget(ctx)
                Surfaces.refresh(ctx)
            }
            Intent.ACTION_TIME_CHANGED, Intent.ACTION_TIMEZONE_CHANGED -> offMain { Surfaces.refresh(ctx) }
        }
    }
}
