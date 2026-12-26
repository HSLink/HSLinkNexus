mod copy_file;
mod find_bl;
mod hslink_backend;
mod probex;
mod sessions;
mod usb_hotplug;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(sessions::Sessions::<hidapi::HidDevice>::default())
        .manage(sessions::Sessions::<probex::Session>::default())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // 启动 USB 热插拔监听
            usb_hotplug::start_hotplug_listener(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            probex::probex_list,
            probex::probex_open,
            probex::probex_hello,
            probex::probex_set_preset,
            probex::probex_set_brightness,
            probex::probex_disconnect,
            probex::probex_settings,
            probex::probex_uf2,
            hslink_backend::hslink_list_device,
            hslink_backend::hslink_open_device,
            hslink_backend::hslink_close_device,
            hslink_backend::hslink_write,
            hslink_backend::hslink_write_wait_rsp,
            find_bl::find_bl,
            copy_file::copy_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
