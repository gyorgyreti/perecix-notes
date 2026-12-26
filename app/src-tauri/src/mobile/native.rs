//! Entry points for the Kotlin side (`Core.kt`). The widget and the scheduled job reach the same state through these
//! as the app; the Kotlin side never reads or writes the files directly.

use std::path::Path;

use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jstring};
use jni::JNIEnv;
use notes_core::Patch;

use super::state;

fn text(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(Into::into).unwrap_or_default()
}

#[no_mangle]
pub extern "system" fn Java_hu_perecix_notes_mobile_Core_open(mut env: JNIEnv, _: JClass, dir: JString, lang: JString) {
    let (dir, lang) = (text(&mut env, &dir), text(&mut env, &lang));
    state::open(Path::new(&dir)).set_system_lang(&lang);
}

#[no_mangle]
pub extern "system" fn Java_hu_perecix_notes_mobile_Core_surfaces(env: JNIEnv, _: JClass) -> jstring {
    let json = serde_json::to_string(&state::surfaces()).unwrap_or_default();
    env.new_string(json).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_hu_perecix_notes_mobile_Core_finish(mut env: JNIEnv, _: JClass, id: JString) {
    let id = text(&mut env, &id);
    state::finish_note(&id);
}

/// A note from a text shared by another app; the answer is its identifier.
#[no_mangle]
pub extern "system" fn Java_hu_perecix_notes_mobile_Core_share(mut env: JNIEnv, _: JClass, shared: JString) -> jstring {
    let shared = text(&mut env, &shared);
    let n = state::create_note(&Patch { text: Some(shared), ..Patch::default() });
    env.new_string(n.id).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_hu_perecix_notes_mobile_Core_unpin(mut env: JNIEnv, _: JClass, id: JString) {
    let id = text(&mut env, &id);
    state::pin(&id, false);
}

#[no_mangle]
pub extern "system" fn Java_hu_perecix_notes_mobile_Core_sync(_: JNIEnv, _: JClass) -> jboolean {
    state::sync_in_background().into()
}

#[no_mangle]
pub extern "system" fn Java_hu_perecix_notes_mobile_Core_foreground(_: JNIEnv, _: JClass, on: jboolean) {
    state::get().set_foreground(on != 0);
}
