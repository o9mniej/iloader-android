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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InspectDeviceRequest {
    pub device_name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsbEndpoint {
    pub address: i32,
    pub direction: String,
    pub endpoint_type: String,
    pub attributes: i32,
    pub max_packet_size: i32,
    pub interval: i32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsbInterface {
    pub id: i32,
    pub alternate_setting: i32,
    pub interface_class: i32,
    pub interface_subclass: i32,
    pub interface_protocol: i32,
    pub endpoints: Vec<UsbEndpoint>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsbDeviceInspection {
    pub device_name: String,
    pub permission_granted: bool,
    pub connection_opened: bool,
    pub interface_count: i32,
    pub interfaces: Vec<UsbInterface>,
}
