package hu.perecix.notes.mobile

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.view.View
import android.widget.RemoteViews

/** A single note on the home screen, in its own shape, with a ✓ button. */
class NoteWidget : AppWidgetProvider() {
    override fun onUpdate(ctx: Context, m: AppWidgetManager, ids: IntArray) = offMain { update(ctx, State.read(ctx), ids) }

    override fun onAppWidgetOptionsChanged(ctx: Context, m: AppWidgetManager, id: Int, options: Bundle) = offMain { update(ctx, State.read(ctx), intArrayOf(id)) }

    override fun onDeleted(ctx: Context, ids: IntArray) {
        val e = prefs(ctx).edit()
        ids.forEach { e.remove(it.toString()) }
        e.apply()
    }

    companion object {
        private fun prefs(ctx: Context) = ctx.getSharedPreferences("widgets", Context.MODE_PRIVATE)

        fun choose(ctx: Context, widget: Int, note: String) = prefs(ctx).edit().putString(widget.toString(), note).apply()

        /** The note's picture for the window that asks about putting it there. */
        internal fun preview(ctx: Context, id: String): RemoteViews? {
            val state = State.read(ctx)
            val note = state.notes.find { it.id == id } ?: return null
            val v = RemoteViews(ctx.packageName, R.layout.widget_note)
            v.setImageViewBitmap(R.id.paper, Paper(ctx, state).note(state.label(note), note.color, note.fontSize, 160, 160))
            v.setViewVisibility(R.id.tick, View.VISIBLE)
            return v
        }

        internal fun update(ctx: Context, state: State, only: IntArray? = null) {
            val m = AppWidgetManager.getInstance(ctx)
            val ids = only ?: m.getAppWidgetIds(ComponentName(ctx, NoteWidget::class.java))
            if (ids.isEmpty()) return
            val paper = Paper(ctx, state)
            for (id in ids) {
                val chosen = prefs(ctx).getString(id.toString(), null)
                val note = state.notes.find { it.id == chosen }
                val o = m.getAppWidgetOptions(id)
                val w = o.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH).takeIf { it > 0 } ?: 160
                val h = o.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT).takeIf { it > 0 } ?: 160
                val v = RemoteViews(ctx.packageName, R.layout.widget_note)
                val text = note?.let { state.label(it) } ?: state.text(if (chosen == null) "pick" else "gone")
                v.setImageViewBitmap(R.id.paper, paper.note(text, note?.color ?: "#fff799", note?.fontSize ?: 10, w.coerceIn(60, 500), h.coerceIn(60, 500)))
                v.setContentDescription(R.id.paper, text)
                if (note != null) {
                    v.setViewVisibility(R.id.tick, View.VISIBLE)
                    v.setContentDescription(R.id.tick, state.text("done"))
                    v.setOnClickPendingIntent(R.id.tick, ActionReceiver.intent(ctx, ActionReceiver.FINISH, note.id))
                    v.setOnClickPendingIntent(R.id.paper, Surfaces.open(ctx, "note/${note.id}"))
                } else {
                    v.setViewVisibility(R.id.tick, View.GONE)
                    val pick = Intent(ctx, PickActivity::class.java).setData(Uri.parse("perecix-notes:pick/$id")).putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id)
                    v.setOnClickPendingIntent(R.id.paper, PendingIntent.getActivity(ctx, 0, pick, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE))
                }
                m.updateAppWidget(id, v)
            }
        }
    }
}
