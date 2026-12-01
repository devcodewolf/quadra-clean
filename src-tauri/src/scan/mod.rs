use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, UNIX_EPOCH};

use jwalk::{Parallelism, WalkDirGeneric};
use serde::Serialize;
use specta::Type;

use crate::index::{NodeKind, ScanIndex};

const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;

/// Progreso parcial enviado a la interfaz cada ~100 ms durante un escaneo.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub files: u32,
    pub dirs: u32,
    #[specta(type = specta_typescript::Number)]
    pub bytes: u64,
    pub inaccessible_folders: u32,
    pub current_path: String,
    #[specta(type = specta_typescript::Number)]
    pub elapsed_ms: u64,
}

/// Estadísticas finales de un escaneo completado.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScanStats {
    pub root_path: String,
    pub files: u32,
    pub dirs: u32,
    #[specta(type = specta_typescript::Number)]
    pub total_bytes: u64,
    pub inaccessible_folders: u32,
    #[specta(type = specta_typescript::Number)]
    pub duration_ms: u64,
}

/// Eventos enviados por el canal Tauri durante un escaneo.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "event", content = "data", rename_all = "camelCase")]
pub enum ScanEvent {
    Progress(ScanProgress),
    Finished(ScanStats),
    Cancelled,
    Error { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    NotFound(String),
    Cancelled,
}

impl std::fmt::Display for ScanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScanError::NotFound(p) => write!(f, "La ruta no existe o no es accesible: {p}"),
            ScanError::Cancelled => write!(f, "Escaneo cancelado por el usuario"),
        }
    }
}

/// Metadatos mínimos extraídos en los hilos de trabajo de jwalk.
#[derive(Debug, Clone, Copy, Default)]
struct EntryMeta {
    size: u64,
    modified: u64,
    is_reparse: bool,
}

fn modified_secs(meta: &std::fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

#[cfg(windows)]
fn is_reparse_point(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

#[cfg(not(windows))]
fn is_reparse_point(meta: &std::fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

/// Recorre `root` en paralelo (solo lectura) y construye un `ScanIndex` compacto.
///
/// - No sigue enlaces simbólicos ni *reparse points*/*junctions* de Windows.
/// - Cuenta carpetas sin permiso de lectura en lugar de fallar.
/// - Comprueba `cancel` tanto en los hilos de `jwalk` como en el bucle principal.
pub fn scan_directory<F>(
    root: &Path,
    cancel: Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<(ScanIndex, ScanStats), ScanError>
where
    F: FnMut(ScanProgress),
{
    if !root.exists() {
        return Err(ScanError::NotFound(root.to_string_lossy().into_owned()));
    }

    let started = Instant::now();
    let mut last_emit = Instant::now();
    let mut index = ScanIndex::new(root.to_path_buf());
    let mut dir_ids: HashMap<PathBuf, u32> = HashMap::new();
    dir_ids.insert(root.to_path_buf(), 0);

    let cancel_worker = Arc::clone(&cancel);
    let walker = WalkDirGeneric::<((), Option<EntryMeta>)>::new(root)
        .follow_links(false)
        .skip_hidden(false)
        .parallelism(Parallelism::RayonDefaultPool {
            busy_timeout: Duration::from_secs(1),
        })
        .process_read_dir(move |_depth, _path, _state, children| {
            if cancel_worker.load(Ordering::Relaxed) {
                children.clear();
                return;
            }

            for entry_res in children.iter_mut() {
                let Ok(entry) = entry_res else {
                    continue;
                };

                // Extraer metadatos en paralelo dentro del pool de Rayon.
                let meta = entry.metadata().ok();
                let is_symlink = entry.file_type().is_symlink();
                let is_reparse = is_symlink || meta.as_ref().is_some_and(is_reparse_point);

                if is_reparse {
                    // Nunca entrar en junctions ni enlaces simbólicos para evitar bucles o doble conteo.
                    entry.read_children = None;
                }

                let (size, modified) = match meta {
                    Some(m) => {
                        let s = if m.is_file() && !is_reparse { m.len() } else { 0 };
                        (s, modified_secs(&m))
                    }
                    None => (0, 0),
                };

                entry.client_state = Some(EntryMeta {
                    size,
                    modified,
                    is_reparse,
                });
            }
        });

    let mut scanned_bytes: u64 = 0;

    for entry_res in walker {
        if cancel.load(Ordering::Relaxed) {
            return Err(ScanError::Cancelled);
        }

        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => {
                index.inaccessible_folders = index.inaccessible_folders.saturating_add(1);
                continue;
            }
        };

        // La raíz ya está en el nodo 0.
        if entry.depth == 0 {
            continue;
        }

        let meta = entry.client_state.unwrap_or_default();
        if meta.is_reparse {
            continue;
        }

        let parent_path = entry.parent_path();
        let Some(&parent_id) = dir_ids.get(parent_path) else {
            continue;
        };

        let name = entry.file_name().to_string_lossy();
        let is_dir = entry.file_type().is_dir();
        let kind = if is_dir { NodeKind::Dir } else { NodeKind::File };

        let node_id = index.add_node(parent_id, &name, kind, meta.size, meta.modified);

        if is_dir {
            dir_ids.insert(entry.path(), node_id);
        } else {
            scanned_bytes = scanned_bytes.saturating_add(meta.size);
        }

        if last_emit.elapsed() >= PROGRESS_INTERVAL {
            last_emit = Instant::now();
            on_progress(ScanProgress {
                files: index.total_files,
                dirs: index.total_dirs,
                bytes: scanned_bytes,
                inaccessible_folders: index.inaccessible_folders,
                current_path: entry.path().to_string_lossy().into_owned(),
                elapsed_ms: started.elapsed().as_millis() as u64,
            });
        }
    }

    if cancel.load(Ordering::Relaxed) {
        return Err(ScanError::Cancelled);
    }

    // Liberar el mapa temporal de rutas antes de finalizar el índice.
    drop(dir_ids);
    index.finalize();

    let stats = ScanStats {
        root_path: root.to_string_lossy().into_owned(),
        files: index.total_files,
        dirs: index.total_dirs,
        total_bytes: index.root_size(),
        inaccessible_folders: index.inaccessible_folders,
        duration_ms: started.elapsed().as_millis() as u64,
    };

    Ok((index, stats))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn scans_temp_tree_and_computes_exact_totals() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path();

        fs::create_dir_all(root.join("big")).unwrap();
        fs::create_dir_all(root.join("small/nested")).unwrap();
        fs::write(root.join("big/video.bin"), vec![0u8; 4_000]).unwrap();
        fs::write(root.join("small/nested/note.txt"), vec![0u8; 500]).unwrap();
        fs::write(root.join("root.dat"), vec![0u8; 100]).unwrap();

        let cancel = Arc::new(AtomicBool::new(false));
        let (index, stats) = scan_directory(root, cancel, |_| {}).expect("scan ok");

        assert_eq!(stats.total_bytes, 4_600);
        assert_eq!(stats.files, 3);
        assert_eq!(stats.dirs, 4); // root, big, small, nested
        assert_eq!(stats.inaccessible_folders, 0);

        let top_names: Vec<&str> = index
            .children(0)
            .into_iter()
            .map(|id| index.node_name(id))
            .collect();
        assert_eq!(top_names, vec!["big", "small", "root.dat"]);
    }

    #[test]
    fn respects_immediate_cancellation() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join("a.bin"), vec![0u8; 64]).unwrap();

        let cancel = Arc::new(AtomicBool::new(true));
        let result = scan_directory(dir.path(), cancel, |_| {});
        assert!(matches!(result, Err(ScanError::Cancelled)));
    }
}
