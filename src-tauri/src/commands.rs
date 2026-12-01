use crate::drives::{self, DriveInfo};

/// Devuelve la lista de unidades montadas en el PC.
#[tauri::command]
#[specta::specta]
pub fn list_drives() -> Result<Vec<DriveInfo>, String> {
    drives::list_drives()
}
