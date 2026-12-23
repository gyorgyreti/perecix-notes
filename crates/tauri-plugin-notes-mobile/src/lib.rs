//! A telefonos program natív része: kezdőképernyős widgetek, „Elöl tartom” értesítések, háttérszinkron. A Kotlin
//! oldal (`android/`) a cetliket a programkönyvtártól kérdezi le (`Core.kt`), saját másolata nincs róluk.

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
    /// A widgetek és az értesítések újrarajzolása a mostani állapotból.
    pub async fn refresh(&self) -> Result<(), String> {
        #[cfg(target_os = "android")]
        self.handle.run_mobile_plugin_async::<serde_json::Value>("refresh", ()).await.map_err(|e| e.to_string())?;
        Ok(())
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
