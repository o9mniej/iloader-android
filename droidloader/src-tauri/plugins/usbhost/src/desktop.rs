use std::marker::PhantomData;
use tauri::{AppHandle, Runtime};

use crate::{Error, Result, UsbDevice, UsbDeviceInspection};

pub struct UsbHost<R: Runtime>(PhantomData<R>);

pub fn init<R: Runtime>(
    _app: &AppHandle<R>,
    _api: tauri::plugin::PluginApi<R, ()>,
) -> Result<UsbHost<R>> {
    Ok(UsbHost(PhantomData))
}

impl<R: Runtime> UsbHost<R> {
    pub fn list_devices(&self) -> Result<Vec<UsbDevice>> {
        Ok(Vec::new())
    }

    pub fn inspect_device(&self, _device_name: String) -> Result<UsbDeviceInspection> {
        Err(Error::Unsupported(
            "USB device inspection is currently implemented on Android only".into(),
        ))
    }
}
