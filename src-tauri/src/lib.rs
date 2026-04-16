/*
 * @Author: 羊驼
 * @Date: 2026-04-16 16:15:36
 * @LastEditors: 羊驼
 * @LastEditTime: 2026-04-16 16:25:40
 * @Description: file content
 */
mod mouse;

use mouse::{start_global_mouse_stream, stop_global_mouse_stream, MouseProcessState};
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(MouseProcessState {
            child: Mutex::new(None),
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![start_global_mouse_stream, stop_global_mouse_stream])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
