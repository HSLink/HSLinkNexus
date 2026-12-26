// ProbeX v2 Control tunnel. Only one management request in flight per session.
use crate::sessions::Sessions;
use nusb::{
    transfer::{Bulk, In, Out},
    DeviceInfo, Endpoint, MaybeFuture,
};
use serde::Serialize;
use std::time::Duration;
use tauri::State;

const CONTROL_INTERFACE: u8 = 0;
const BULK_IN: u8 = 0x81;
const BULK_OUT: u8 = 0x02;
const PROTOCOL_MAJOR: u8 = 2;
const HEADER_SIZE: usize = 8;
const MAX_BODY: u16 = 8180;
const HSLINK_PRO: u8 = 3;
const CHERRY_UF2: u8 = 2;
const CAPS: u8 = 0;
const READ_LEVEL: u8 = 1;
const SET_LEVEL: u8 = 2;
const CAN_MEASURE: u8 = 1;
const CAN_READ: u8 = 1 << 2;
const CAN_SET: u8 = 1 << 3;
const VREF_VALID: u8 = 1;
const VOLTAGE_MATCHED: u8 = 1 << 1;
const PORT_ENABLED: u8 = 1 << 2;
const RECONNECT: u8 = 1;

pub const USB_ID: (u16, u16) = (0x34b7, 0x8003);
const TIMEOUT: Duration = Duration::from_secs(1);
const HELLO: u8 = 1;
const INFO: u8 = 0x0b;
const ELECTRICAL: u8 = 0x27;
const BRIGHTNESS: u8 = 0x28;
const LED_STATE: u8 = 0x29;
const ENTER_BOOTLOADER: u8 = 0x0a;

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("USB: {0}")]
    Usb(String),
    #[error("Invalid ProbeX response")]
    Invalid,
    #[error("ProbeX command {0:#04x}, status {1:#04x}")]
    Status(u8, u8),
    #[error("ProbeX busy")]
    Busy,
    #[error("Unsupported setting")]
    Unsupported,
}
type Result<T> = std::result::Result<T, Error>;
fn usb(e: impl std::fmt::Display) -> Error {
    Error::Usb(e.to_string())
}

#[derive(Clone, Debug, Serialize)]
pub struct Info {
    serial: Option<String>,
    version: String,
    hardware: Option<String>,
}

fn firmware(data: &[u8], serial: Option<String>) -> Result<Option<Info>> {
    let [1, profile, ver, sha, utc, tail @ ..] = data else {
        return Err(Error::Invalid);
    };
    let end = *ver as usize + *sha as usize + *utc as usize;
    let hardware = match tail.get(end..) {
        Some([a, b, c]) => Some(format!("{a}.{b}.{c}")),
        Some([]) => None,
        _ => return Err(Error::Invalid),
    };
    // akaLink Lite and HSLink Pro share the USB product name.
    if *profile != HSLINK_PRO {
        return Ok(None);
    }
    let version = std::str::from_utf8(&tail[..*ver as usize])
        .map_err(|_| Error::Invalid)?
        .to_owned();
    Ok(Some(Info {
        serial,
        version,
        hardware,
    }))
}

fn request(tag: u16, op: u8, data: &[u8]) -> Vec<u8> {
    let mut frame = vec![0, 0];
    frame.extend(tag.to_le_bytes());
    frame.extend((data.len() as u16).to_le_bytes());
    frame.extend([op, 0]);
    frame.extend(data);
    frame
}
fn response(tag: u16, op: u8, frame: &[u8]) -> Result<&[u8]> {
    let [0, flags, a, b, c, d, code, status, body @ ..] = frame else {
        return Err(Error::Invalid);
    };
    if *code != op
        || [*a, *b] != tag.to_le_bytes()
        || u16::from_le_bytes([*c, *d]) as usize != body.len()
        || body.len() > MAX_BODY as usize
    {
        return Err(Error::Invalid);
    }
    match (*flags, *status) {
        (1, 0) => Ok(body),
        (5, 4) => Err(Error::Busy),
        (5, 1..=255) => Err(Error::Status(op, *status)),
        _ => Err(Error::Invalid),
    }
}

pub struct Session {
    input: Endpoint<Bulk, In>,
    output: Endpoint<Bulk, Out>,
    tag: u16,
}
#[derive(Debug, Serialize)]
struct Electrical {
    mask: u16,
    preset: u8,
    vref_mv: Option<u16>,
    io_mv: u16,
    matched: bool,
    enabled: bool,
}
#[derive(Debug, Serialize)]
pub struct Settings {
    electrical: Option<Electrical>,
    brightness: Option<u8>,
    led: Option<u8>,
}

fn optional<T>(r: Result<T>) -> Result<Option<T>> {
    match r {
        Err(Error::Status(_, 1 | 13)) => Ok(None),
        other => other.map(Some),
    }
}

impl Session {
    fn open(di: &DeviceInfo) -> Result<Self> {
        let device = di.open().wait().map_err(usb)?;
        let interface = device
            .claim_interface(CONTROL_INTERFACE)
            .wait()
            .map_err(usb)?;
        let mut s = Self {
            input: interface.endpoint(BULK_IN).map_err(usb)?,
            output: interface.endpoint(BULK_OUT).map_err(usb)?,
            tag: 0,
        };
        s.hello()?;
        Ok(s)
    }
    fn call(&mut self, op: u8, data: &[u8]) -> Result<Vec<u8>> {
        self.tag = self.tag.wrapping_add(1).max(1);
        let frame = request(self.tag, op, data);
        let len = frame.len();
        let tx = self.output.transfer_blocking(frame.into(), TIMEOUT);
        tx.status.map_err(usb)?;
        if tx.actual_len != len {
            return Err(Error::Invalid);
        }
        let packet = self.input.max_packet_size();
        let size = (HEADER_SIZE + MAX_BODY as usize).next_multiple_of(packet);
        let buf = self.input.allocate(size);
        let rx = self
            .input
            .transfer_blocking(buf, TIMEOUT)
            .into_result()
            .map_err(usb)?;
        Ok(response(self.tag, op, &rx)?.to_vec())
    }
    fn fixed<const N: usize>(&mut self, op: u8, data: &[u8]) -> Result<[u8; N]> {
        self.call(op, data)?.try_into().map_err(|_| Error::Invalid)
    }
    fn hello(&mut self) -> Result<()> {
        let [lo, hi] = MAX_BODY.to_le_bytes();
        let hello = self.fixed::<13>(HELLO, &[PROTOCOL_MAJOR, PROTOCOL_MAJOR, 0, lo, hi])?;
        if hello[0] != PROTOCOL_MAJOR {
            return Err(Error::Invalid);
        }
        Ok(())
    }
    fn electrical(&mut self) -> Result<Option<Electrical>> {
        let Some([2, caps, _, _, lo, hi, _, _, _, _]) = optional(self.fixed(ELECTRICAL, &[CAPS]))?
        else {
            return Ok(None);
        };
        if caps & CAN_READ == 0 {
            return Ok(None);
        }
        let Some([preset, flags, a, b, c, d]) = optional(self.fixed(ELECTRICAL, &[READ_LEVEL]))?
        else {
            return Ok(None);
        };
        Ok(Some(Electrical {
            mask: if caps & CAN_SET != 0 {
                u16::from_le_bytes([lo, hi])
            } else {
                0
            },
            preset,
            vref_mv: (caps & CAN_MEASURE != 0 && flags & VREF_VALID != 0)
                .then(|| u16::from_le_bytes([a, b])),
            io_mv: u16::from_le_bytes([c, d]),
            matched: flags & VOLTAGE_MATCHED != 0,
            enabled: flags & PORT_ENABLED != 0,
        }))
    }

    fn settings(&mut self) -> Result<Settings> {
        Ok(Settings {
            electrical: self.electrical()?,
            brightness: optional(self.fixed::<1>(BRIGHTNESS, &[]))?.map(|v| v[0]),
            led: optional(self.fixed::<1>(LED_STATE, &[]))?.map(|v| v[0]),
        })
    }

    fn set_preset(&mut self, preset: u8) -> Result<bool> {
        let e = self.electrical()?.ok_or(Error::Unsupported)?;
        if preset >= u16::BITS as u8 || e.mask & (1 << preset) == 0 {
            return Err(Error::Unsupported);
        }
        let [actual, flags] = self.fixed(ELECTRICAL, &[SET_LEVEL, preset])?;
        if actual != preset {
            return Err(Error::Invalid);
        }
        Ok(flags & RECONNECT != 0)
    }
    fn set_brightness(&mut self, percent: u8) -> Result<u8> {
        if percent > 100 {
            return Err(Error::Unsupported);
        }
        Ok(self.fixed::<1>(BRIGHTNESS, &[percent])?[0])
    }
    fn uf2(&mut self) -> Result<()> {
        // Omitting the destination would enter ROM ISP.
        self.fixed::<0>(ENTER_BOOTLOADER, &[CHERRY_UF2]).map(|_| ())
    }
}

fn devices() -> Result<impl Iterator<Item = DeviceInfo>> {
    Ok(nusb::list_devices()
        .wait()
        .map_err(usb)?
        .filter(|d| (d.vendor_id(), d.product_id()) == USB_ID))
}

fn key(di: &DeviceInfo) -> String {
    format!("{}:{}", di.bus_id(), di.device_address())
}
type Handles<'a> = State<'a, Sessions<Session>>;

#[tauri::command(async)]
pub fn probex_list() -> std::result::Result<Vec<String>, String> {
    Ok(devices()
        .map_err(|e| e.to_string())?
        .map(|d| key(&d))
        .collect())
}

fn identify(handles: &Sessions<Session>, id: String) -> std::result::Result<Option<Info>, String> {
    let di = devices()
        .map_err(|e| e.to_string())?
        .find(|d| key(d) == id)
        .ok_or("ProbeX disconnected")?;
    let info = handles.open(
        id.clone(),
        || Session::open(&di),
        |s| firmware(&s.call(INFO, &[])?, di.serial_number().map(str::to_owned)),
    )?;
    if info.is_none() {
        handles.close(&id)?
    }
    Ok(info)
}

#[tauri::command(async)]
pub fn probex_open(handles: Handles<'_>, id: String) -> std::result::Result<Option<Info>, String> {
    identify(&handles, id)
}

#[tauri::command(async)]
pub fn probex_disconnect(handles: Handles<'_>, id: String) -> std::result::Result<(), String> {
    handles.close(&id)
}

#[tauri::command(async)]
pub fn probex_hello(handles: Handles<'_>, id: String) -> std::result::Result<(), String> {
    handles.with(&id, Session::hello)
}

#[tauri::command(async)]
pub fn probex_settings(handles: Handles<'_>, id: String) -> std::result::Result<Settings, String> {
    handles.with(&id, Session::settings)
}

#[tauri::command(async)]
pub fn probex_set_preset(
    handles: Handles<'_>,
    id: String,
    preset: u8,
) -> std::result::Result<bool, String> {
    handles.with(&id, |s| s.set_preset(preset))
}

#[tauri::command(async)]
pub fn probex_set_brightness(
    handles: Handles<'_>,
    id: String,
    percent: u8,
) -> std::result::Result<u8, String> {
    handles.with(&id, |s| s.set_brightness(percent))
}

#[tauri::command(async)]
pub fn probex_uf2(handles: Handles<'_>, id: String) -> std::result::Result<(), String> {
    handles.with(&id, Session::uf2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn control_frames() {
        assert_eq!(
            request(1, HELLO, &[2, 2, 0, 244, 31]),
            [0, 0, 1, 0, 5, 0, 1, 0, 2, 2, 0, 244, 31]
        );
        let frame = [0, 1, 1, 2, 1, 0, BRIGHTNESS, 0, 50];
        assert_eq!(response(513, BRIGHTNESS, &frame).unwrap(), &[50]);
        assert!(response(1, BRIGHTNESS, &frame).is_err());
        assert!(response(513, LED_STATE, &frame).is_err());
        for end in 0..frame.len() {
            assert!(response(513, BRIGHTNESS, &frame[..end]).is_err())
        }
        assert!(matches!(
            response(1, ENTER_BOOTLOADER, &[0, 5, 1, 0, 0, 0, 10, 4]),
            Err(Error::Busy)
        ));
        assert!(
            optional(response(1, BRIGHTNESS, &[0, 5, 1, 0, 0, 0, 40, 13]))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn hslink_profile_only() {
        let parse = |bytes: &[u8]| firmware(bytes, None);
        let info = parse(&[1, 3, 2, 1, 1, b'v', b'1', 65, 66, 1, 3, 1])
            .unwrap()
            .unwrap();
        assert_eq!(info.hardware.as_deref(), Some("1.3.1"));
        assert_eq!(info.version, "v1");
        assert!(parse(&[1, 6, 0, 0, 0]).unwrap().is_none());
        assert!(parse(&[1, 3, 1, 255, 1]).is_err());
        assert!(parse(&[1, 3, 0, 0, 0]).unwrap().unwrap().hardware.is_none());
    }

    fn connected() -> (Sessions<Session>, String) {
        let handles = Sessions::default();
        let list = probex_list().unwrap();
        assert_eq!(list.len(), 1);
        let id = list[0].clone();
        let info = identify(&handles, id.clone()).unwrap().unwrap();
        println!("ProbeX {info:?}");
        (handles, id)
    }

    #[test]
    #[ignore = "Requires one HSLink Pro with ProbeX and one CherryDAP"]
    fn dual_device() {
        use crate::hslink_backend as hid;
        let (handles, id) = connected();
        let nonce = || handles.with(&id, |s| s.fixed::<4>(7, &[])).unwrap();
        let before = nonce();
        let list = hid::hslink_list_device().unwrap();
        assert_eq!(list.len(), 1);
        let cherry = hid::open(&list[0]).unwrap();
        for (name, field) in [("Hello", "model"), ("get_setting", "power")] {
            let value = hid::request(&cherry, &serde_json::json!({"name":name})).unwrap();
            println!("CherryDAP {value}");
            assert!(value.get(field).is_some());
        }
        assert!(probex_list().unwrap().contains(&id));
        assert_eq!(before, nonce());
        println!("{:?}", handles.with(&id, Session::settings).unwrap());
        handles.close(&id).unwrap();
        assert!(handles.with(&id, Session::settings).is_err());
        assert!(identify(&handles, id).unwrap().is_some());
    }
    #[test]
    #[ignore = "Requires an idle HSLink Pro. Temporarily changes LED brightness."]
    fn settings_roundtrip() {
        let (handles, id) = connected();
        let read = || handles.with(&id, Session::settings).unwrap();
        let state = read();
        let original = state.brightness.unwrap();
        let temp = if original == 100 { 99 } else { original + 1 };
        let changed = handles.with(&id, |s| {
            s.set_brightness(temp)?;
            s.settings()
        });
        handles.with(&id, |s| s.set_brightness(original)).unwrap();
        assert_eq!(read().brightness, Some(original));
        assert_eq!(changed.unwrap().brightness, Some(temp));
        let preset = state.electrical.unwrap().preset;
        if handles.with(&id, |s| s.set_preset(preset)).unwrap() {
            handles.with(&id, Session::hello).unwrap();
        }
        assert_eq!(read().electrical.unwrap().preset, preset);
    }
    #[test]
    #[ignore = "Reboots the attached HSLink Pro into CherryUF2"]
    fn enter_uf2() {
        let (handles, id) = connected();
        handles.with(&id, Session::uf2).unwrap();
    }
}
