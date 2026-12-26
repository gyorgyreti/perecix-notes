package hu.perecix.notes.mobile

import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat

/** The reminders outside the app: an alarm of the system for the next one, and a notification of those that speak. */
internal object Reminders {
    private const val CHANNEL = "reminders"
    private const val TAG = "due"
    private const val SHOWN = "shown"

    private fun prefs(ctx: Context) = ctx.getSharedPreferences("reminders", Context.MODE_PRIVATE)

    /** Android has taken every notification down: they are to be shown again. */
    fun forget(ctx: Context) = prefs(ctx).edit().remove(SHOWN).apply()

    @Synchronized
    fun update(ctx: Context, state: State) {
        alarm(ctx, state.alarm)
        val due = state.notes.filter { it.due != null }
        val nm = NotificationManagerCompat.from(ctx)
        val system = ctx.getSystemService(NotificationManager::class.java)
        for (n in system.activeNotifications) {
            if (n.tag == TAG && due.none { it.id.hashCode() == n.id }) nm.cancel(TAG, n.id)
        }
        // One that was swiped away does not come back at every refresh.
        val before = prefs(ctx).getStringSet(SHOWN, null).orEmpty()
        val now = mutableSetOf<String>()
        val allowed = nm.areNotificationsEnabled()
        for (n in due) {
            val key = "${n.id}@${n.due}"
            if (key in before || allowed && show(ctx, state, n)) now.add(key)
        }
        if (now != before) prefs(ctx).edit().putStringSet(SHOWN, now).apply()
    }

    private fun show(ctx: Context, state: State, n: Note): Boolean {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            ctx.getSystemService(NotificationManager::class.java)
                .createNotificationChannel(NotificationChannel(CHANNEL, state.text("reminders"), NotificationManager.IMPORTANCE_HIGH))
        }
        val lines = state.label(n).split("\n", limit = 2)
        val b = NotificationCompat.Builder(ctx, CHANNEL)
            .setSmallIcon(R.drawable.ic_mark)
            .setColor(0xFF4E7364.toInt())
            .setContentTitle(lines[0])
            .setContentText(lines.getOrNull(1)?.replace('\n', ' '))
            .setStyle(lines.getOrNull(1)?.let { NotificationCompat.BigTextStyle().bigText(it) })
            .setCategory(NotificationCompat.CATEGORY_REMINDER)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setDefaults(NotificationCompat.DEFAULT_ALL)
            .setWhen(n.due ?: 0)
            .setShowWhen(true)
            .setGroup("due-${n.id}")
            .setContentIntent(Surfaces.open(ctx, "note/${n.id}"))
            .addAction(R.drawable.ic_tick, state.text("done"), ActionReceiver.intent(ctx, ActionReceiver.FINISH, n.id))
            .addAction(0, state.text("later"), Surfaces.open(ctx, "note/${n.id}/later"))
        return try {
            NotificationManagerCompat.from(ctx).notify(TAG, n.id.hashCode(), b.build())
            true
        } catch (e: SecurityException) {
            Log.w("PerecixNotes", "no permission for notifications", e)
            false
        }
    }

    private fun alarm(ctx: Context, at: Long?) {
        val m = ctx.getSystemService(AlarmManager::class.java)
        val pi = PendingIntent.getBroadcast(ctx, 0, Intent(ctx, AlarmReceiver::class.java), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        if (at == null) return m.cancel(pi)
        // To the minute, even if the phone is asleep. If the user has forbidden that, a little later.
        if (Build.VERSION.SDK_INT < 31 || m.canScheduleExactAlarms()) m.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
        else m.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
    }
}

/** The next reminder's time has come. */
class AlarmReceiver : BroadcastReceiver() {
    override fun onReceive(ctx: Context, intent: Intent) = offMain { Surfaces.refresh(ctx) }
}
