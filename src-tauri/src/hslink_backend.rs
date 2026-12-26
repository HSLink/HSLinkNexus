use crate::sessions::Sessions;
use hidapi::{HidApi, HidDevice};
use serde_json::Value;
use tauri::State;

pub const USB_ID: (u16, u16) = (0x0D28, 0x0204);
const MANUFACTURER: &str = "CherryUSB";
const REQUEST_REPORT: u8 = 1;
const RESPONSE_REPORT: u8 = 2;
const REPORT_SIZE: usize = 1024;
const TIMEOUT_MS: i32 = 1000;

#[derive(Debug, thiserror::Error)]
pub enum HSLinkError {
    #[error("HSLinkError: Device not found")]
    DeviceNotFound,
    #[error("HSLinkError: {0}")]
    Hid(#[from] hidapi::HidError),
    #[error("HSLinkError: Invalid HID response")]
    Response,
    #[error("HSLinkError: {0}")]
    Json(#[from] serde_json::Error),
}

impl serde::Serialize for HSLinkError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

fn matching(api: &HidApi) -> impl Iterator<Item = &hidapi::DeviceInfo> {
    api.device_list().filter(|d| {
        (d.vendor_id(), d.product_id()) == USB_ID && d.manufacturer_string() == Some(MANUFACTURER)
    })
}

#[tauri::command(async)]
pub fn hslink_list_device() -> Result<Vec<String>, HSLinkError> {
    let api = HidApi::new()?;
    let devices = matching(&api)
        .filter_map(|d| d.serial_number().map(str::to_owned))
        .collect();
    Ok(devices)
}

pub fn open(id: &str) -> Result<HidDevice, HSLinkError> {
    let api = HidApi::new()?;
    let info = matching(&api)
        .find(|d| d.serial_number() == Some(id))
        .ok_or(HSLinkError::DeviceNotFound)?;
    Ok(info.open_device(&api)?)
}

fn write(device: &HidDevice, message: &Value) -> Result<(), HSLinkError> {
    let mut report = vec![REQUEST_REPORT];
    serde_json::to_writer(&mut report, message)?;
    report.push(0);
    device.write(&report)?;
    Ok(())
}

pub fn request(device: &HidDevice, message: &Value) -> Result<Value, HSLinkError> {
    write(device, message)?;
    let mut buf = [0; REPORT_SIZE];
    let size = device.read_timeout(&mut buf, TIMEOUT_MS)?;
    let Some((&RESPONSE_REPORT, body)) = buf[..size].split_first() else {
        return Err(HSLinkError::Response);
    };
    let end = body
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(body.len());
    Ok(serde_json::from_slice(&body[..end])?)
}

type Handles<'a> = State<'a, Sessions<HidDevice>>;

#[tauri::command(async)]
pub fn hslink_open_device(handles: Handles<'_>, id: String) -> Result<Value, String> {
    handles.open(
        id.clone(),
        || open(&id),
        |d| request(d, &serde_json::json!({"name":"Hello"})),
    )
}

#[tauri::command(async)]
pub fn hslink_close_device(handles: Handles<'_>, id: String) -> Result<(), String> {
    handles.close(&id)
}

#[tauri::command(async)]
pub fn hslink_write(handles: Handles<'_>, id: String, message: Value) -> Result<(), String> {
    handles.with(&id, |d| write(d, &message))
}

#[tauri::command(async)]
pub fn hslink_write_wait_rsp(
    handles: Handles<'_>,
    id: String,
    message: Value,
) -> Result<Value, String> {
    handles.with(&id, |d| request(d, &message))
}
