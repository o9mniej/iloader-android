use serde::Serialize;
use tauri::Manager;
use tauri_plugin_usbhost::{UsbDevice, UsbDeviceInspection, UsbHostExt};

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

#[tauri::command]
fn inspect_usb_device(
    app: tauri::AppHandle,
    device_name: String,
) -> Result<UsbDeviceInspection, String> {
    app.usbhost()
        .inspect_device(device_name)
        .map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_usbhost::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            get_runtime_info,
            list_usb_devices,
            inspect_usb_device
        ])
        .run(tauri::generate_context!())
        .expect("error while running DroidLoader");
}
