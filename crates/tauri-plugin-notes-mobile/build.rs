const COMMANDS: &[&str] = &["route", "keyboard", "notifications", "theme", "widget", "leave", "register_listener", "remove_listener"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).android_path("android").build();
}
