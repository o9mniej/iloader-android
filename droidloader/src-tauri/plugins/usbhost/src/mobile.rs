use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Runtime,
};

use crate::{
    models::{UsbDeviceInspection, UsbDevicesResponse, InspectDeviceRequest},
    Result, UsbDevice,
};

pub struct UsbHost<R: Runtime>(PluginHandle<R>);

pub fn init<R: Runtime>(
    _app: &AppHandle<R>,
    api: PluginApi<R, ()>,
) -> Result<UsbHost<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin(
        "dev.o9mniej.droidloader.usbhost",
        "UsbHostPlugin",
    )?;

    Ok(UsbHost(handle))
}

impl<R: Runtime> UsbHost<R> {
    pub fn list_devices(&self) -> Result<Vec<UsbDevice>> {
        let response: UsbDevicesResponse =
            self.0.run_mobile_plugin("listDevices", ())?;
        Ok(response.devices)
    }

    pub fn inspect_device(&self, device_name: String) -> Result<UsbDeviceInspection> {
        self.0
            .run_mobile_plugin(
                "inspectDevice",
                InspectDeviceRequest { device_name },
            )
            .map_err(Into::into)
    }
}
