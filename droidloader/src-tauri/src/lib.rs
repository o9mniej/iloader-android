mod account;

use account::{
    delete_account, force_disable_keyring, invalidate_account, keyring_available,
    logged_in_as, login_new, login_stored, reset_anisette_state, SideloaderMutex,
};
use isideload::util::{fs_storage::FsStorage, storage::SideloadingStorage};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{Manager, State};
use tauri_plugin_usbhost::{UsbDevice, UsbDeviceInspection, UsbHostExt};

pub fn sideloading_storage(app: &tauri::AppHandle) -> Result<Box<dyn SideloadingStorage>, String> {
    let dir = app.path().app_data_dir().map_err(|e| format!("Failed to locate app data directory: {e}"))?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create app data directory: {e}"))?;
    Ok(Box::new(FsStorage::new(dir)))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeInfo {
    platform: String,
    version: String,
    usb_host_available: bool,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeviceInfo {
    name: String,
    id: u32,
    uuid: String,
    connection_type: String,
    version: String,
}

#[derive(Serialize)]
struct DeviceError {
    #[serde(rename = "type")]
    kind: String,
    message: String,
}

struct SelectedDevice(Mutex<Option<DeviceInfo>>);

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
    app.usbhost().list_devices().map_err(|error| error.to_string())
}

#[tauri::command]
fn inspect_usb_device(app: tauri::AppHandle, device_name: String) -> Result<UsbDeviceInspection, String> {
    app.usbhost().inspect_device(device_name).map_err(|error| error.to_string())
}

#[tauri::command]
fn list_devices(app: tauri::AppHandle) -> Vec<Result<DeviceInfo, DeviceError>> {
    match app.usbhost().list_devices() {
        Ok(devices) => devices.into_iter().map(|device| {
            let identity = format!("{}:{}:{}", device.device_name, device.vendor_id, device.product_id);
            let id = (u32::from(device.vendor_id) << 16) | u32::from(device.product_id);
            let name = device.product_name
                .filter(|value| !value.trim().is_empty())
                .or(device.manufacturer_name.filter(|value| !value.trim().is_empty()))
                .unwrap_or_else(|| format!("USB device {:04X}:{:04X}", device.vendor_id, device.product_id));
            Ok(DeviceInfo {
                name, id, uuid: identity, connection_type: "USB".into(),
                version: "Not queried yet".into(),
            })
        }).collect(),
        Err(error) => vec![Err(DeviceError { kind: "misc".into(), message: format!("Unable to enumerate Android USB devices: {error}") })],
    }
}

#[tauri::command]
fn set_selected_device(state: State<'_, SelectedDevice>, device: Option<DeviceInfo>) -> Result<(), String> {
    *state.0.lock().map_err(|_| "Device state lock poisoned".to_string())? = device;
    Ok(())
}

#[tauri::command]
fn has_stored_rppairing(_device: DeviceInfo) -> bool { false }

#[tauri::command]
fn cancel_pairing() {}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_usbhost::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            app.manage(SelectedDevice(Mutex::new(None)));
            app.manage(SideloaderMutex(Mutex::new(None)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_runtime_info, list_usb_devices, inspect_usb_device, list_devices,
            set_selected_device, has_stored_rppairing, cancel_pairing,
            login_new, login_stored, logged_in_as, invalidate_account,
            delete_account, keyring_available, force_disable_keyring, reset_anisette_state
        ])
        .run(tauri::generate_context!())
        .expect("error while running DroidLoader");
}
