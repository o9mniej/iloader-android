use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod error;
mod models;

pub use error::{Error, Result};
pub use models::{UsbDevice, UsbDeviceInspection};

#[cfg(desktop)]
pub use desktop::UsbHost;
#[cfg(mobile)]
pub use mobile::UsbHost;

pub trait UsbHostExt<R: Runtime> {
    fn usbhost(&self) -> &UsbHost<R>;
}

impl<R: Runtime, T: Manager<R>> UsbHostExt<R> for T {
    fn usbhost(&self) -> &UsbHost<R> {
        self.state::<UsbHost<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("usbhost")
        .setup(|app, api| {
            #[cfg(mobile)]
            let usbhost = mobile::init(app, api)?;
            #[cfg(desktop)]
            let usbhost = desktop::init(app, api)?;
            app.manage(usbhost);
            Ok(())
        })
        .build()
}
