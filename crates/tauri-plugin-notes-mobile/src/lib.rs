//! The phone app's native part: home screen widgets, "Keep in front" notifications, background sync. The Kotlin
//! side (`android/`) asks the program library for the notes (`Core.kt`), it has no copy of its own.

#[cfg(target_os = "android")]
use tauri::plugin::PluginHandle;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime};

pub struct NotesMobile<R: Runtime> {
    #[cfg(target_os = "android")]
    handle: PluginHandle<R>,
    #[cfg(not(target_os = "android"))]
    _runtime: std::marker::PhantomData<fn() -> R>,
}

impl<R: Runtime> NotesMobile<R> {
    /// Redraws the widgets and the notifications from the current state.
    pub async fn refresh(&self) -> Result<(), String> {
        #[cfg(target_os = "android")]
        self.handle.run_mobile_plugin_async::<serde_json::Value>("refresh", ()).await.map_err(|e| e.to_string())?;
        Ok(())
    }

    /// While the user signs in to Google in the browser, the app has to stay awake in the background.
    pub fn signing_in(&self, _on: bool, _text: &str) {
        #[cfg(target_os = "android")]
        let _ = self.handle.run_mobile_plugin::<serde_json::Value>("signingIn", serde_json::json!({ "on": _on, "text": _text }));
    }
}

pub trait NotesMobileExt<R: Runtime> {
    fn notes_mobile(&self) -> &NotesMobile<R>;
}

impl<R: Runtime, T: Manager<R>> NotesMobileExt<R> for T {
    fn notes_mobile(&self) -> &NotesMobile<R> {
        self.state::<NotesMobile<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("notes-mobile")
        .setup(|app, _api| {
            app.manage(NotesMobile::<R> {
                #[cfg(target_os = "android")]
                handle: _api.register_android_plugin("hu.perecix.notes.mobile", "NotesPlugin")?,
                #[cfg(not(target_os = "android"))]
                _runtime: Default::default(),
            });
            Ok(())
        })
        .build()
}
