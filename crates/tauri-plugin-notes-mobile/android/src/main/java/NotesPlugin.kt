package hu.perecix.notes.mobile

import android.Manifest
import android.app.Activity
import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Intent
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.NotificationManagerCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import app.tauri.annotation.Command
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import kotlin.concurrent.thread

private const val NOTIFY = "notify"

/** A megnyitott app és a rendszer közti kapcsolat: honnan indították, billentyűzet, engedély, rendszersávok. */
@TauriPlugin(permissions = [Permission(strings = [Manifest.permission.POST_NOTIFICATIONS], alias = NOTIFY)])
class NotesPlugin(private val activity: Activity) : Plugin(activity) {
    private var web: WebView? = null
    private var route: String? = null

    override fun load(webView: WebView) {
        web = webView
        Core.ready(activity)
        route = activity.intent?.getStringExtra(Surfaces.ROUTE)
        // A lap a rendszersávok és a billentyűzet közötti helyet kapja meg, így a gombok mindig elérhetők.
        val root = activity.findViewById<View>(android.R.id.content)
        ViewCompat.setOnApplyWindowInsetsListener(root) { v, i ->
            val b = i.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
            v.setPadding(b.left, b.top, b.right, b.bottom)
            WindowInsetsCompat.CONSUMED
        }
        ViewCompat.requestApplyInsets(root)
        Thread { Surfaces.refresh(activity.applicationContext) }.start()
    }

    override fun onNewIntent(intent: Intent) {
        val r = intent.getStringExtra(Surfaces.ROUTE) ?: return
        route = r
        trigger("route", JSObject())
    }

    override fun onResume(activity: AppCompatActivity) {
        Core.ready(activity).foreground(true)
    }

    /** Háttérbe kerüléskor a rendszer bármikor megállíthatja a folyamatot: a feltöltést egy időzített munka fejezi be. */
    override fun onStop(activity: AppCompatActivity) {
        Core.foreground(false)
        val app = activity.applicationContext
        Thread { if (State.read(app).signedIn) SyncWorker.soon(app) }.start()
    }

    /** A widgetről vagy értesítésről kért képernyő; egyszer adja vissza. */
    @Command
    fun route(invoke: Invoke) {
        val r = JSObject()
        r.put("route", route)
        route = null
        invoke.resolve(r)
    }

    @Command
    fun keyboard(invoke: Invoke) {
        activity.runOnUiThread {
            web?.let {
                it.requestFocus()
                WindowCompat.getInsetsController(activity.window, it).show(WindowInsetsCompat.Type.ime())
            }
            invoke.resolve()
        }
    }

    /** Szabad-e értesítést kitenni; ha még nem kérdeztük, most kérdezi meg az Android. */
    @Command
    fun notifications(invoke: Invoke) {
        if (Build.VERSION.SDK_INT >= 33 && !allowed()) requestPermissionForAlias(NOTIFY, invoke, "answered") else answered(invoke)
    }

    @PermissionCallback
    fun answered(invoke: Invoke) {
        invoke.resolve(JSObject().put("allowed", allowed()))
    }

    private fun allowed() = NotificationManagerCompat.from(activity).areNotificationsEnabled()

    /** Widget kitétele a kezdőképernyőre: `id` esetén az a cetli, különben az egész lista. A rendszer még rákérdez. */
    @Command
    fun widget(invoke: Invoke) {
        val note = invoke.getArgs().optString("id")
        val m = AppWidgetManager.getInstance(activity)
        if (Build.VERSION.SDK_INT < 26 || !m.isRequestPinAppWidgetSupported) return invoke.resolve(JSObject().put("asked", false))
        if (note.isEmpty()) {
            val asked = m.requestPinAppWidget(ComponentName(activity, ListWidget::class.java), null, null)
            return invoke.resolve(JSObject().put("asked", asked))
        }
        thread {
            val extras = Bundle()
            runCatching { NoteWidget.preview(activity, note) }.getOrNull()?.let { extras.putParcelable(AppWidgetManager.EXTRA_APPWIDGET_PREVIEW, it) }
            val asked = m.requestPinAppWidget(ComponentName(activity, NoteWidget::class.java), extras, ActionReceiver.placed(activity, note))
            invoke.resolve(JSObject().put("asked", asked))
        }
    }

    /** A rendszersávok az app témáját követik. */
    @Command
    fun theme(invoke: Invoke) {
        val a = invoke.getArgs()
        val dark = a.optBoolean("dark")
        val color = runCatching { Color.parseColor(a.optString("color")) }.getOrDefault(Color.BLACK)
        activity.runOnUiThread {
            activity.findViewById<View>(android.R.id.content).setBackgroundColor(color)
            WindowCompat.getInsetsController(activity.window, activity.window.decorView).run {
                isAppearanceLightStatusBars = !dark
                isAppearanceLightNavigationBars = !dark
            }
            invoke.resolve()
        }
    }

    @Command
    fun refresh(invoke: Invoke) {
        val app = activity.applicationContext
        Thread {
            runCatching { Surfaces.refresh(app) }.onFailure { android.util.Log.e("PerecixNotes", "widgetek", it) }
            invoke.resolve()
        }.start()
    }
}
