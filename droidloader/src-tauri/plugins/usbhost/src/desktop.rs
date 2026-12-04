use std::marker::PhantomData;
use tauri::{AppHandle, Runtime};

use crate::{Result, UsbDevice};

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
}
