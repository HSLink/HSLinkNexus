// The frontend chooses which devices to keep open. Lock the whole request/response
// transaction so a concurrent refresh cannot swap the handle mid-transfer.
use std::{collections::HashMap, sync::Mutex};

pub struct Sessions<T>(Mutex<HashMap<String, T>>);

impl<T> Default for Sessions<T> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<T> Sessions<T> {
    pub fn open<R, E: ToString>(
        &self,
        id: String,
        open: impl FnOnce() -> Result<T, E>,
        identify: impl FnOnce(&mut T) -> Result<R, E>,
    ) -> Result<R, String> {
        let mut devices = self.0.lock().map_err(|e| e.to_string())?;
        // A webview reload can leave a previous handle behind.
        devices.remove(&id);
        let mut session = open().map_err(|e| e.to_string())?;
        let info = identify(&mut session).map_err(|e| e.to_string())?;
        devices.insert(id, session);
        Ok(info)
    }
    pub fn with<R, E: ToString>(
        &self,
        id: &str,
        action: impl FnOnce(&mut T) -> Result<R, E>,
    ) -> Result<R, String> {
        let mut devices = self.0.lock().map_err(|e| e.to_string())?;
        let device = devices.get_mut(id).ok_or("Device disconnected")?;
        action(device).map_err(|e| e.to_string())
    }
    pub fn close(&self, id: &str) -> Result<(), String> {
        self.0.lock().map_err(|e| e.to_string())?.remove(id);
        Ok(())
    }
}
