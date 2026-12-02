use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, UNIX_EPOCH};

use parking_lot::Mutex;
use rayon::prelude::*;
use serde::Serialize;
use specta::Type;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

use crate::index::{NodeKind, ScanIndex};
use crate::rules::{self, steam::SteamCatalog};

const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
#[cfg(windows)]
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0010;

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
    #[specta(type = specta_typescript::Number)]
    pub ram_bytes: u64,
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

fn current_process_ram_bytes() -> u64 {
    let Ok(pid) = sysinfo::get_current_pid() else {
        return 0;
    };
    let Ok(mut sys) = System::new() else {
        return 0;
    };
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    sys.process(pid).map_or(0, |p| p.memory())
}

fn modified_secs(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

#[cfg(windows)]
fn classify_metadata(meta: &fs::Metadata) -> (bool, bool) {
    use std::os::windows::fs::MetadataExt;
    let attrs = meta.file_attributes();
    let is_reparse = (attrs & FILE_ATTRIBUTE_REPARSE_POINT) != 0;
    let is_dir = (attrs & FILE_ATTRIBUTE_DIRECTORY) != 0;
    (is_dir, is_reparse)
}

#[cfg(not(windows))]
fn classify_metadata(meta: &fs::Metadata) -> (bool, bool) {
    let ft = meta.file_type();
    (ft.is_dir(), ft.is_symlink())
}

struct FileEntry {
    name: String,
    size: u64,
    modified: u64,
}

struct DirEntryItem {
    name: String,
    path: PathBuf,
    modified: u64,
}

struct WalkContext<F> {
    index: Mutex<ScanIndex>,
    cancel: Arc<AtomicBool>,
    excluded: Vec<String>,
    files_count: AtomicU32,
    dirs_count: AtomicU32,
    inaccessible_count: AtomicU32,
    bytes_count: AtomicU64,
    started: Instant,
    progress_gate: Mutex<(Instant, F)>,
}

fn normalize_excluded(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

impl<F: FnMut(ScanProgress) + Send> WalkContext<F> {
    fn is_excluded(&self, path: &Path) -> bool {
        if self.excluded.is_empty() {
            return false;
        }
        let norm = normalize_excluded(path);
        self.excluded.contains(&norm)
    }
    fn maybe_emit_progress(&self, current_path: &Path) {
        let Some(mut gate) = self.progress_gate.try_lock() else {
            return;
        };
        if gate.0.elapsed() < PROGRESS_INTERVAL {
            return;
        }
        gate.0 = Instant::now();
        (gate.1)(ScanProgress {
            files: self.files_count.load(Ordering::Relaxed),
            dirs: self.dirs_count.load(Ordering::Relaxed),
            bytes: self.bytes_count.load(Ordering::Relaxed),
            inaccessible_folders: self.inaccessible_count.load(Ordering::Relaxed),
            current_path: current_path.to_string_lossy().into_owned(),
            elapsed_ms: self.started.elapsed().as_millis() as u64,
        });
    }
}

fn walk_dir_parallel<F: FnMut(ScanProgress) + Send>(
    dir_path: &Path,
    parent_id: u32,
    ctx: &WalkContext<F>,
) {
    if ctx.cancel.load(Ordering::Relaxed) {
        return;
    }

    let read_dir = match fs::read_dir(dir_path) {
        Ok(rd) => rd,
        Err(_) => {
            ctx.inaccessible_count.fetch_add(1, Ordering::Relaxed);
            return;
        }
    };

    let mut local_files: Vec<FileEntry> = Vec::new();
    let mut local_dirs: Vec<DirEntryItem> = Vec::new();
    let mut local_bytes: u64 = 0;

    for entry_res in read_dir {
        if ctx.cancel.load(Ordering::Relaxed) {
            return;
        }

        let Ok(entry) = entry_res else {
            ctx.inaccessible_count.fetch_add(1, Ordering::Relaxed);
            continue;
        };

        // En Windows, DirEntry::metadata() lee WIN32_FIND_DATAW ya en caché (0 llamadas extra al disco).
        let Ok(meta) = entry.metadata() else {
            ctx.inaccessible_count.fetch_add(1, Ordering::Relaxed);
            continue;
        };

        let (is_dir, is_reparse) = classify_metadata(&meta);
        if is_reparse {
            continue;
        }

        let name = entry.file_name().to_string_lossy().into_owned();
        let modified = modified_secs(&meta);

        if is_dir {
            let entry_path = entry.path();
            if ctx.is_excluded(&entry_path) {
                continue;
            }
            local_dirs.push(DirEntryItem {
                name,
                path: entry_path,
                modified,
            });
        } else {
            let size = meta.len();
            local_bytes = local_bytes.saturating_add(size);
            local_files.push(FileEntry {
                name,
                size,
                modified,
            });
        }
    }

    if ctx.cancel.load(Ordering::Relaxed) {
        return;
    }

    let files_added = local_files.len() as u32;
    let dirs_added = local_dirs.len() as u32;

    // Insertar todos los hijos de esta carpeta en un solo bloqueo breve.
    // Los padres siempre se insertan antes de bajar a sus subcarpetas (parent_id < child_id).
    let mut next_dirs: Vec<(PathBuf, u32)> = Vec::with_capacity(local_dirs.len());
    {
        let mut idx = ctx.index.lock();
        for f in local_files {
            idx.add_node(parent_id, &f.name, NodeKind::File, f.size, f.modified);
        }
        for d in local_dirs {
            let child_id = idx.add_node(parent_id, &d.name, NodeKind::Dir, 0, d.modified);
            next_dirs.push((d.path, child_id));
        }
    }

    if files_added > 0 {
        ctx.files_count.fetch_add(files_added, Ordering::Relaxed);
    }
    if dirs_added > 0 {
        ctx.dirs_count.fetch_add(dirs_added, Ordering::Relaxed);
    }
    if local_bytes > 0 {
        ctx.bytes_count.fetch_add(local_bytes, Ordering::Relaxed);
    }

    ctx.maybe_emit_progress(dir_path);

    if next_dirs.is_empty() {
        return;
    }

    if next_dirs.len() == 1 {
        let (sub_path, sub_id) = &next_dirs[0];
        walk_dir_parallel(sub_path, *sub_id, ctx);
        return;
    }

    next_dirs.into_par_iter().for_each(|(sub_path, sub_id)| {
        walk_dir_parallel(&sub_path, sub_id, ctx);
    });
}

/// Recorre `root` en paralelo (solo lectura) y construye un `ScanIndex` compacto.
///
/// - Usa `std::fs::read_dir` + `rayon` aprovechando los metadatos en caché de Windows.
/// - No sigue enlaces simbólicos ni *reparse points*/*junctions*.
/// - Cuenta carpetas sin permiso de lectura en lugar de fallar.
pub fn scan_directory<F>(
    root: &Path,
    cancel: Arc<AtomicBool>,
    steam: &SteamCatalog,
    excluded_paths: &[String],
    on_progress: F,
) -> Result<(ScanIndex, ScanStats), ScanError>
where
    F: FnMut(ScanProgress) + Send,
{
    if !root.exists() {
        return Err(ScanError::NotFound(root.to_string_lossy().into_owned()));
    }

    let excluded: Vec<String> = excluded_paths
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| normalize_excluded(Path::new(s)))
        .collect();

    let started = Instant::now();
    let ctx = WalkContext {
        index: Mutex::new(ScanIndex::new(root.to_path_buf())),
        cancel: Arc::clone(&cancel),
        excluded,
        files_count: AtomicU32::new(0),
        dirs_count: AtomicU32::new(1),
        inaccessible_count: AtomicU32::new(0),
        bytes_count: AtomicU64::new(0),
        started,
        progress_gate: Mutex::new((started, on_progress)),
    };

    walk_dir_parallel(root, 0, &ctx);

    if cancel.load(Ordering::Relaxed) {
        return Err(ScanError::Cancelled);
    }

    let mut index = ctx.index.into_inner();
    index.inaccessible_folders = ctx.inaccessible_count.load(Ordering::Relaxed);
    index.finalize();
    rules::classify_index(&mut index, steam);

    let stats = ScanStats {
        root_path: root.to_string_lossy().into_owned(),
        files: index.total_files,
        dirs: index.total_dirs,
        total_bytes: index.root_size(),
        inaccessible_folders: index.inaccessible_folders,
        duration_ms: started.elapsed().as_millis() as u64,
        ram_bytes: current_process_ram_bytes(),
    };

    Ok((index, stats))
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let steam = SteamCatalog::default();
        let (index, stats) = scan_directory(root, cancel, &steam, &[], |_| {}).expect("scan ok");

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

        // Verificar que las rutas excluidas se omiten del escaneo
        let excluded = vec![root.join("big").to_string_lossy().into_owned()];
        let (_, stats_ex) = scan_directory(
            root,
            Arc::new(AtomicBool::new(false)),
            &steam,
            &excluded,
            |_| {},
        )
        .expect("scan with exclusion ok");
        assert_eq!(stats_ex.total_bytes, 600);
        assert_eq!(stats_ex.files, 2);
    }

    #[test]
    fn respects_immediate_cancellation() {
        let dir = tempdir().expect("tempdir");
        fs::write(dir.path().join("a.bin"), vec![0u8; 64]).unwrap();

        let cancel = Arc::new(AtomicBool::new(true));
        let steam = SteamCatalog::default();
        let result = scan_directory(dir.path(), cancel, &steam, &[], |_| {});
        assert!(matches!(result, Err(ScanError::Cancelled)));
    }
}
