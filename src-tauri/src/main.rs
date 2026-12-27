#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use mau_phim_service::{Failure, Reply, Service};
use tauri::{State, async_runtime::spawn_blocking, ipc::Response};

/// Mọi lệnh đi qua đây, trên luồng riêng để cửa sổ không bị đứng khi đọc ảnh.
#[tauri::command]
async fn call(service: State<'_, Service>, command: String, args: serde_json::Value) -> Result<Response, Failure> {
    let service = service.inner().clone();
    let reply = spawn_blocking(move || service.call(&command, args)).await;
    match reply.map_err(|e| Failure::crashed(&e.to_string()))?? {
        Reply::Json(value) => Ok(Response::new(value.to_string())),
        Reply::Jpeg(bytes) => Ok(Response::new(bytes)),
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Service::default())
        .invoke_handler(tauri::generate_handler![call])
        .run(tauri::generate_context!())
        .expect("không mở được cửa sổ");
}
