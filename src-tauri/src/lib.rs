// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use pulldown_cmark::{html, Parser};

#[tauri::command]
fn markup(text: &str) -> String {
    let parser = Parser::new(text);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![markup])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
