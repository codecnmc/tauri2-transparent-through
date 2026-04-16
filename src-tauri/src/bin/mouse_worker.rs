/*
 * @Date: 2026-04-12 19:43:18
 * @LastEditors: 羊驼
 * @LastEditTime: 2026-04-12 19:43:21
 * @FilePath: \opencode-pet\src-tauri\src\bin\mouse_worker.rs
 */
use rdev::{listen, Event, EventType};
use serde::Serialize;
use std::io::{self, Write};

#[derive(Serialize)]
struct MousePos {
    x: f64,
    y: f64,
}

fn main() {
    let callback = move |event: Event| {
        if let EventType::MouseMove { x, y } = event.event_type {
            let data = MousePos { x, y };

            if let Ok(json) = serde_json::to_string(&data) {
                println!("{}", json);
                let _ = io::stdout().flush();
            }
        }
    };

    if let Err(e) = listen(callback) {
        eprintln!("rdev error: {:?}", e);
    }
}