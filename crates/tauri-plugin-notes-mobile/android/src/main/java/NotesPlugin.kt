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

/** The link between the open app and the system: where it was started from, keyboard, permission, system bars. */
@TauriPlugin(permissions = [Permission(strings = [Manifest.permission.POST_NOTIFICATIONS], alias = NOTIFY)])
class NotesPlugin(private val activity: Activity) : Plugin(activity) {
    private var web: WebView? = null
    private var route: String? = null

    override fun load(webView: WebView) {
        web = webView
        Core.ready(activity)
        route = activity.intent?.getStringExtra(Surfaces.ROUTE)
        // The page gets the room between the system bars and the keyboard, so the buttons can always be reached.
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

    /** In the background the system can stop the process at any time: a scheduled job finishes the upload. */
    override fun onStop(activity: AppCompatActivity) {
        // Android can restart the window right after the start, before the notes are open.
        Core.ready(activity).foreground(false)
        val app = activity.applicationContext
        Thread { if (State.read(app).signedIn) SyncWorker.soon(app) }.start()
    }

    /** The screen asked for by a widget or a notification; returned once. */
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

    /** Whether a notification may be shown; if we have not asked yet, Android asks now. */
    @Command
    fun notifications(invoke: Invoke) {
        if (Build.VERSION.SDK_INT >= 33 && !allowed()) requestPermissionForAlias(NOTIFY, invoke, "answered") else answered(invoke)
    }

    @PermissionCallback
    fun answered(invoke: Invoke) {
        invoke.resolve(JSObject().put("allowed", allowed()))
    }

    private fun allowed() = NotificationManagerCompat.from(activity).areNotificationsEnabled()

    /** Puts a widget on the home screen: that note for an `id`, otherwise the whole list. The system still asks. */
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

    /** Back on the first screen: the app goes to the background and stays as it is. */
    @Command
    fun leave(invoke: Invoke) {
        activity.moveTaskToBack(true)
        invoke.resolve()
    }

    /** Between `on` and off the app stays awake in the background too, so that the browser's answer gets here. */
    @Command
    fun signingIn(invoke: Invoke) {
        val a = invoke.getArgs()
        if (a.optBoolean("on")) SignInService.start(activity, a.optString("text")) else SignInService.stop(activity)
        invoke.resolve()
    }

    /** The system bars follow the app's theme. */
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
            runCatching { Surfaces.refresh(app) }.onFailure { android.util.Log.e("PerecixNotes", "widgets", it) }
            invoke.resolve()
        }.start()
    }
}
