package hu.perecix.notes.mobile

import android.app.Activity
import android.appwidget.AppWidgetManager
import android.content.Intent
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

/** Which note the widget should show: when it is placed, when it is changed, or if the old note is done. */
class PickActivity : AppCompatActivity() {
    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        val widget = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        val result = Intent().putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widget)
        setResult(Activity.RESULT_CANCELED, result)
        if (widget == AppWidgetManager.INVALID_APPWIDGET_ID) return finish()

        val state = State.read(this)
        val paper = Paper(this, state)
        val dp = resources.displayMetrics.density
        fun px(v: Int) = (v * dp).toInt()
        val ink = (if (state.dark) 0xFFF2F2EF else 0xFF26282B).toInt()

        val column = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        column.addView(TextView(this).apply {
            text = state.text("pick")
            textSize = 22f
            setTextColor(ink)
            setPadding(px(4), px(16), 0, px(16))
            ViewCompat.setAccessibilityHeading(this, true)
        })
        val width = ((resources.displayMetrics.widthPixels / dp).toInt() - 32).coerceIn(200, 560)
        for (n in state.notes) {
            column.addView(ImageView(this).apply {
                setImageBitmap(paper.row(state.label(n), n.color, width, 72, 0, 22f))
                contentDescription = state.label(n)
                isFocusable = true
                setOnClickListener {
                    NoteWidget.choose(this@PickActivity, widget, n.id)
                    setResult(Activity.RESULT_OK, result)
                    val app = applicationContext
                    Thread { Surfaces.refresh(app) }.start()
                    finish()
                }
            }, LinearLayout.LayoutParams(px(width), px(72)).apply { bottomMargin = px(12) })
        }
        if (state.notes.isEmpty()) {
            column.addView(TextView(this).apply {
                text = state.text("empty")
                textSize = 17f
                setTextColor(ink)
                setPadding(px(4), px(8), 0, px(24))
                setOnClickListener { startActivity(Surfaces.openIntent(context, "new")); finish() }
            })
        }
        val scroll = ScrollView(this).apply {
            setBackgroundColor((if (state.dark) 0xFF17191C else 0xFFF7F7F6).toInt())
            clipToPadding = false
            addView(LinearLayout(context).apply { gravity = Gravity.CENTER_HORIZONTAL; addView(column) })
        }
        WindowCompat.setDecorFitsSystemWindows(window, false)
        WindowCompat.getInsetsController(window, scroll).run {
            isAppearanceLightStatusBars = !state.dark
            isAppearanceLightNavigationBars = !state.dark
        }
        ViewCompat.setOnApplyWindowInsetsListener(scroll) { v: View, i ->
            val b = i.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
            v.setPadding(b.left + px(16), b.top, b.right + px(16), b.bottom)
            i
        }
        setContentView(scroll)
    }
}
