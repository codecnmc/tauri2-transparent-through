/*
 * @Date: 2026-04-12 19:43:51
 * @LastEditors: 羊驼
 * @LastEditTime: 2026-04-12 19:43:56
 * @FilePath: \opencode-pet\src-tauri\src\mouse.rs
 */
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use tauri::{Emitter, State, WebviewWindow};

pub struct MouseProcessState {
    pub child: Mutex<Option<Child>>,
}

#[tauri::command]
pub fn start_global_mouse_stream(
    window: WebviewWindow,
    state: State<MouseProcessState>,
) {
    let mut guard = state.child.lock().unwrap();

    if guard.is_some() {
        return;
    }

    let mut child = Command::new("cargo")
        .args(["run", "--bin", "mouse_worker"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to start mouse worker");

    let stdout = child.stdout.take().unwrap();

    let latest = Arc::new(Mutex::new(None::<String>));

    // =========================
    // 线程1：读取数据（不丢，只覆盖）
    // =========================
    let latest_reader = latest.clone();
    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);

        for line in reader.lines() {
            if let Ok(line) = line {
                *latest_reader.lock().unwrap() = Some(line);
            }
        }
    });

    // =========================
    // 线程2：限频发送（60FPS）
    // =========================
    let window_clone = window.clone();
    std::thread::spawn(move || {
        let mut last_emit = Instant::now();
        let mut last_sent = String::new();

        loop {
            if last_emit.elapsed() >= Duration::from_millis(16) {
                if let Some(data) = latest.lock().unwrap().clone() {
                    // 避免重复发送
                    if data != last_sent {
                        let _ = window_clone.emit("device-mouse-move", data.clone());
                        last_sent = data;
                    }
                }

                last_emit = Instant::now();
            }

            std::thread::sleep(Duration::from_millis(1));
        }
    });

    *guard = Some(child);
}

#[tauri::command]
pub fn stop_global_mouse_stream(
    state: State<MouseProcessState>,
) {
    let mut guard = state.child.lock().unwrap();

    if let Some(mut child) = guard.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}