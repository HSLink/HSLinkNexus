#[cfg(target_os = "linux")]
mod find_bl_linux;
#[cfg(target_os = "macos")]
mod find_bl_macos;
#[cfg(target_os = "windows")]
mod find_bl_win;

#[cfg(target_os = "linux")]
use find_bl_linux::find_bl as platform_find_bl;
#[cfg(target_os = "macos")]
use find_bl_macos::find_bl as platform_find_bl;
#[cfg(target_os = "windows")]
use find_bl_win::find_bl as platform_find_bl;

const VOLUME_NAME: &str = "CHERRYUF2";

#[tauri::command(async)]
pub fn find_bl() -> Option<String> {
    platform_find_bl()
}
