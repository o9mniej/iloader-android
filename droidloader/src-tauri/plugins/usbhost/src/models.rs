use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsbDevice {
    pub device_name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub device_class: u16,
    pub device_subclass: u16,
    pub device_protocol: u16,
    pub manufacturer_name: Option<String>,
    pub product_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsbDevicesResponse {
    pub devices: Vec<UsbDevice>,
}
