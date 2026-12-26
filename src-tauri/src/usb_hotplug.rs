use nusb::hotplug::HotplugEvent;
use std::{thread, time::Duration};
use tauri::{AppHandle, Emitter};

// The event is an invalidation signal. The frontend reconciles both transports.
pub fn start_hotplug_listener(app: AppHandle) {
    thread::spawn(move || {
        let events = match nusb::watch_devices() {
            Ok(events) => events,
            Err(e) => {
                eprintln!("USB hotplug unavailable: {e}");
                return;
            }
        };
        for event in futures_lite::stream::block_on(events) {
            if let HotplugEvent::Connected(info) = event {
                let id = (info.vendor_id(), info.product_id());
                if ![crate::hslink_backend::USB_ID, crate::probex::USB_ID].contains(&id) {
                    continue;
                }
                // HID enumeration may finish after the USB notification.
                thread::sleep(Duration::from_millis(500));
            }
            let _ = app.emit("hslink-device-changed", ());
        }
    });
}
