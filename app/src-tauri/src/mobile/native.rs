//! Belépési pontok a Kotlin oldalnak (`Core.kt`). A widget és az időzített munka ezeken át éri el ugyanazt az
//! állapotot, amit az app; a Kotlin oldal a fájlokat soha nem olvassa vagy írja közvetlenül.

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
    state::update_note(&id, &Patch { done: Some(true), visible: Some(false), ..Patch::default() });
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
