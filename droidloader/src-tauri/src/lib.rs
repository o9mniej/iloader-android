use serde::Serialize;
use tauri::Manager;
use tauri_plugin_usbhost::{UsbDevice, UsbHostExt};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeInfo {
    platform: String,
    version: String,
    usb_host_available: bool,
}

#[tauri::command]
fn get_runtime_info() -> RuntimeInfo {
    RuntimeInfo {
        platform: std::env::consts::OS.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        usb_host_available: cfg!(target_os = "android"),
    }
}

#[tauri::command]
fn list_usb_devices(app: tauri::AppHandle) -> Result<Vec<UsbDevice>, String> {
    app.usbhost()
        .list_devices()
        .map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_usbhost::init())
        .invoke_handler(tauri::generate_handler![
            get_runtime_info,
            list_usb_devices
        ])
        .run(tauri::generate_context!())
        .expect("error while running DroidLoader");
}
