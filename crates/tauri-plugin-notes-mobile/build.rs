const COMMANDS: &[&str] = &["route", "keyboard", "notifications", "theme", "widget"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).android_path("android").build();
}
