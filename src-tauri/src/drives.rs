use serde::Serialize;
use specta::Type;
use sysinfo::{DiskKind, Disks};

/// Información básica de una unidad montada en el sistema.
#[derive(Debug, Clone, Serialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DriveInfo {
    pub letter: String,
    pub mount_point: String,
    pub label: String,
    pub kind: String,
    pub file_system: String,
    #[specta(type = specta_typescript::Number)]
    pub total_bytes: u64,
    #[specta(type = specta_typescript::Number)]
    pub available_bytes: u64,
    #[specta(type = specta_typescript::Number)]
    pub used_bytes: u64,
    pub is_system: bool,
}

/// Extrae la letra de unidad en Windows (por ejemplo `"C:\\"` -> `"C:"`).
fn extract_letter(mount_point: &str) -> String {
    let trimmed = mount_point.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        return mount_point.to_string();
    }
    trimmed.to_uppercase()
}

fn format_disk_kind(kind: DiskKind) -> &'static str {
    match kind {
        DiskKind::SSD => "SSD",
        DiskKind::HDD => "HDD",
        DiskKind::Unknown(_) => "Unidad",
    }
}

fn system_drive_letter() -> String {
    std::env::var("SystemDrive")
        .map(|v| v.trim().to_uppercase())
        .unwrap_or_else(|_| "C:".to_string())
}

/// Lista las unidades montadas en el equipo (solo lectura).
pub fn list_drives() -> Result<Vec<DriveInfo>, String> {
    let disks = Disks::new_with_refreshed_list()
        .map_err(|err| format!("No se pudieron leer las unidades: {err}"))?;
    let sys_drive = system_drive_letter();

    let mut drives: Vec<DriveInfo> = disks
        .iter()
        .filter(|disk| disk.total_space() > 0)
        .map(|disk| {
            let mount_point = disk.mount_point().to_string_lossy().to_string();
            let letter = extract_letter(&mount_point);
            let raw_name = disk.name().to_string_lossy().trim().to_string();
            let label = if raw_name.is_empty() {
                "Disco local".to_string()
            } else {
                raw_name
            };
            let file_system = disk.file_system().to_string_lossy().trim().to_string();
            let total_bytes = disk.total_space();
            let available_bytes = disk.available_space();
            let used_bytes = total_bytes.saturating_sub(available_bytes);
            let is_system = letter == sys_drive;

            DriveInfo {
                letter,
                mount_point,
                label,
                kind: format_disk_kind(disk.kind()).to_string(),
                file_system: if file_system.is_empty() {
                    "Desconocido".to_string()
                } else {
                    file_system
                },
                total_bytes,
                available_bytes,
                used_bytes,
                is_system,
            }
        })
        .collect();

    drives.sort_by(|a, b| {
        b.is_system
            .cmp(&a.is_system)
            .then_with(|| a.letter.cmp(&b.letter))
    });
    drives.dedup_by(|a, b| a.mount_point.eq_ignore_ascii_case(&b.mount_point));

    Ok(drives)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_letter_normalizes_windows_mount_points() {
        assert_eq!(extract_letter("c:\\"), "C:");
        assert_eq!(extract_letter("D:\\"), "D:");
        assert_eq!(extract_letter("e:/"), "E:");
    }

    #[test]
    fn list_drives_returns_valid_mounted_drives() {
        let drives = list_drives().expect("list_drives debe devolver Ok");
        assert!(!drives.is_empty(), "Debe detectar al menos una unidad");

        for drive in &drives {
            assert!(drive.total_bytes > 0);
            assert!(drive.used_bytes <= drive.total_bytes);
            assert_eq!(
                drive.used_bytes + drive.available_bytes.min(drive.total_bytes),
                drive.total_bytes
            );
        }
    }
}
