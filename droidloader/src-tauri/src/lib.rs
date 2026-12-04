use serde::Serialize;
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeInfo { platform: String, version: String, usb_host_available: bool }
#[tauri::command]
fn get_runtime_info() -> RuntimeInfo {
    RuntimeInfo {
        platform: std::env::consts::OS.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        usb_host_available: cfg!(target_os = "android"),
    }
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_runtime_info])
        .run(tauri::generate_context!())
        .expect("error while running DroidLoader");
}