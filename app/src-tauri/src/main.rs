// Windowson ne nyíljon konzolablak a kiadott változatban.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    perecix_notes_lib::run()
}
