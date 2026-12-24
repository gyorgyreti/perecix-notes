package hu.perecix.notes.mobile

import android.app.Activity
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Typeface
import android.net.Uri
import android.os.Bundle
import android.text.SpannableString
import android.text.style.StyleSpan
import android.view.View
import android.widget.RemoteViews
import android.widget.RemoteViewsService

/** All the notes not done, in a list that can be scrolled. */
class ListWidget : AppWidgetProvider() {
    override fun onUpdate(ctx: Context, m: AppWidgetManager, ids: IntArray) = offMain { update(ctx, State.read(ctx), ids) }

    override fun onAppWidgetOptionsChanged(ctx: Context, m: AppWidgetManager, id: Int, options: Bundle) = offMain { update(ctx, State.read(ctx), intArrayOf(id)) }

    companion object {
        @Suppress("DEPRECATION") // the newer list interface exists only from Android 12 on
        internal fun update(ctx: Context, state: State, only: IntArray? = null) {
            val m = AppWidgetManager.getInstance(ctx)
            val ids = only ?: m.getAppWidgetIds(ComponentName(ctx, ListWidget::class.java))
            for (id in ids) {
                val v = RemoteViews(ctx.packageName, R.layout.widget_list)
                fun tint(view: Int, color: Long) = v.setInt(view, "setColorFilter", color.toInt())
                val ink = if (state.dark) 0xFFF2F2EF else 0xFF26282B
                tint(R.id.panel, if (state.dark) 0xFF1D2024 else 0xFFFFFFFF)
                tint(R.id.logo_line, ink)
                tint(R.id.logo_dot, if (state.dark) 0xFF3CCB8B else 0xFF1FA971)
                tint(R.id.add_back, if (state.dark) 0xFF3F5E52 else 0xFF4E7364)
                tint(R.id.add_plus, if (state.dark) 0xFFE8F2ED else 0xFFFFFFFF)
                v.setTextColor(R.id.title, ink.toInt())
                v.setTextColor(R.id.empty, (if (state.dark) 0xFFB4B6B4 else 0xFF5B5F64).toInt())
                v.setTextViewText(R.id.title, SpannableString("Perecix Notes").apply { setSpan(StyleSpan(Typeface.BOLD), 0, 7, 0) })
                v.setTextViewText(R.id.empty, state.text("empty"))
                v.setContentDescription(R.id.add, state.text("new"))
                v.setOnClickPendingIntent(R.id.add, Surfaces.open(ctx, "new"))
                v.setOnClickPendingIntent(R.id.head, Surfaces.open(ctx, ""))
                v.setOnClickPendingIntent(R.id.empty, Surfaces.open(ctx, "new"))
                v.setViewVisibility(R.id.empty, if (state.notes.isEmpty()) View.VISIBLE else View.GONE)
                v.setRemoteAdapter(R.id.list, Intent(ctx, ListService::class.java).setData(Uri.parse("perecix-notes:list/$id")).putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id))
                // The rows fill in what should happen, so this has to be changeable; its target is fixed even so.
                val row = Intent(ctx, RowActivity::class.java)
                v.setPendingIntentTemplate(R.id.list, PendingIntent.getActivity(ctx, 0, row, PendingIntent.FLAG_UPDATE_CURRENT or if (android.os.Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0))
                m.updateAppWidget(id, v)
            }
            if (ids.isNotEmpty()) m.notifyAppWidgetViewDataChanged(ids, R.id.list)
        }
    }
}

class ListService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory = Rows(applicationContext, intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, 0))

    private class Rows(private val ctx: Context, private val widget: Int) : RemoteViewsFactory {
        private lateinit var state: State
        private lateinit var paper: Paper
        private var width = 300

        override fun onCreate() {}
        override fun onDestroy() {}
        override fun onDataSetChanged() {
            state = State.read(ctx)
            paper = Paper(ctx, state)
            val w = AppWidgetManager.getInstance(ctx).getAppWidgetOptions(widget).getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH)
            width = (if (w > 0) w - 24 else 300).coerceIn(80, 700)
        }

        override fun getCount() = state.notes.size
        override fun getViewAt(i: Int): RemoteViews? {
            val n = state.notes.getOrNull(i) ?: return null
            val v = RemoteViews(ctx.packageName, R.layout.widget_row)
            v.setImageViewBitmap(R.id.paper, paper.row(state.label(n).replace('\n', ' '), n.color, width, 60, 56))
            v.setContentDescription(R.id.paper, state.label(n))
            v.setContentDescription(R.id.tick, state.text("done"))
            v.setOnClickFillInIntent(R.id.paper, Intent().putExtra("id", n.id))
            v.setOnClickFillInIntent(R.id.tick, Intent().putExtra("id", n.id).putExtra("finish", true))
            return v
        }

        override fun getLoadingView(): RemoteViews? = null
        override fun getViewTypeCount() = 1
        override fun getItemId(i: Int) = state.notes.getOrNull(i)?.id?.hashCode()?.toLong() ?: i.toLong()
        override fun hasStableIds() = true
    }
}

/** An invisible step when a row of the list is tapped. */
class RowActivity : Activity() {
    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        val id = intent.getStringExtra("id")
        if (id != null) {
            if (intent.getBooleanExtra("finish", false)) {
                sendBroadcast(Intent(this, ActionReceiver::class.java).setAction(ActionReceiver.FINISH).putExtra("id", id))
            } else {
                startActivity(Surfaces.openIntent(this, "note/$id"))
            }
        }
        finish()
    }
}
