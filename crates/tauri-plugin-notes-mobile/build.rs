const COMMANDS: &[&str] = &["route", "keyboard", "notifications", "theme", "widget", "leave"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).android_path("android").build();
}
