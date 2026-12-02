use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::index::{ScanIndex, NONE_NODE};
use crate::rules::{self, steam::SteamCatalog, SafetyLevel};

/// Modo de borrado elegido por el usuario (Papelera por defecto).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum DeleteMode {
    Trash,
    Permanent,
}

/// Resultado individual por cada elemento intentado borrar.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteItemResult {
    pub node_id: u32,
    pub name: String,
    pub path: String,
    pub ok: bool,
    #[specta(type = specta_typescript::Number)]
    pub freed_bytes: u64,
    pub error: Option<String>,
}

/// Resumen completo tras ejecutar `delete_items`.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteSummary {
    pub deleted_count: u32,
    pub failed_count: u32,
    #[specta(type = specta_typescript::Number)]
    pub total_freed_bytes: u64,
    pub results: Vec<DeleteItemResult>,
}

fn has_selected_ancestor(index: &ScanIndex, node_id: u32, selected: &HashSet<u32>) -> bool {
    let Some(node) = index.nodes.get(node_id as usize) else {
        return false;
    };
    let mut cur = node.parent;
    while cur != NONE_NODE && cur != 0 {
        if selected.contains(&cur) {
            return true;
        }
        cur = index.nodes[cur as usize].parent;
    }
    false
}

fn is_strictly_inside_root(path: &Path, root: &Path) -> bool {
    path != root && path.starts_with(root)
}

/// Borra los nodos solicitados aplicando TODAS las protecciones de seguridad en Rust
/// y actualiza el índice en memoria sin necesidad de reescanear.
pub fn delete_items_in_index(
    index: &mut ScanIndex,
    steam: &SteamCatalog,
    node_ids: &[u32],
    mode: DeleteMode,
) -> DeleteSummary {
    let unique_set: HashSet<u32> = node_ids.iter().copied().collect();
    let mut seen: HashSet<u32> = HashSet::with_capacity(unique_set.len());

    let mut results: Vec<DeleteItemResult> = Vec::new();
    let mut deleted_count: u32 = 0;
    let mut failed_count: u32 = 0;
    let mut total_freed_bytes: u64 = 0;

    for &node_id in node_ids {
        if !seen.insert(node_id) {
            continue;
        }

        // Si ya vamos a borrar una carpeta padre en este mismo lote, omitir el hijo redundante.
        if has_selected_ancestor(index, node_id, &unique_set) {
            continue;
        }

        if node_id == 0 {
            failed_count += 1;
            results.push(DeleteItemResult {
                node_id,
                name: index.root_path.to_string_lossy().into_owned(),
                path: index.root_path.to_string_lossy().into_owned(),
                ok: false,
                freed_bytes: 0,
                error: Some("No se puede borrar la carpeta raíz del escaneo.".to_string()),
            });
            continue;
        }

        let Some(node) = index.nodes.get(node_id as usize).copied() else {
            failed_count += 1;
            results.push(DeleteItemResult {
                node_id,
                name: format!("#{node_id}"),
                path: String::new(),
                ok: false,
                freed_bytes: 0,
                error: Some("Elemento no encontrado en el índice.".to_string()),
            });
            continue;
        };

        let name = index.node_name(node_id).to_string();
        let path = index.node_path(node_id);
        let path_str = path.to_string_lossy().into_owned();

        if node.deleted {
            continue;
        }

        // Regla de oro 1: la ruta debe estar estrictamente dentro de la raíz escaneada.
        if !is_strictly_inside_root(&path, &index.root_path) {
            failed_count += 1;
            results.push(DeleteItemResult {
                node_id,
                name,
                path: path_str,
                ok: false,
                freed_bytes: 0,
                error: Some("Bloqueado por seguridad: ruta fuera del escaneo activo.".to_string()),
            });
            continue;
        }

        // Regla de oro 2: re-evaluar las reglas de seguridad en Rust antes de tocar el disco.
        let assessment = rules::assess_path(&path, node.is_dir(), steam);
        if assessment.level == SafetyLevel::Danger {
            failed_count += 1;
            results.push(DeleteItemResult {
                node_id,
                name,
                path: path_str,
                ok: false,
                freed_bytes: 0,
                error: Some(format!(
                    "Bloqueado por seguridad ({}): {}",
                    assessment.label, assessment.reason
                )),
            });
            continue;
        }

        let io_result = match mode {
            DeleteMode::Trash => trash::delete(&path).map_err(|e| e.to_string()),
            DeleteMode::Permanent => {
                if node.is_dir() {
                    fs::remove_dir_all(&path).map_err(|e| e.to_string())
                } else {
                    fs::remove_file(&path).map_err(|e| e.to_string())
                }
            }
        };

        match io_result {
            Ok(()) => {
                let freed = index.mark_deleted(node_id);
                deleted_count += 1;
                total_freed_bytes = total_freed_bytes.saturating_add(freed);
                results.push(DeleteItemResult {
                    node_id,
                    name,
                    path: path_str,
                    ok: true,
                    freed_bytes: freed,
                    error: None,
                });
            }
            Err(err) => {
                failed_count += 1;
                results.push(DeleteItemResult {
                    node_id,
                    name,
                    path: path_str,
                    ok: false,
                    freed_bytes: 0,
                    error: Some(err),
                });
            }
        }
    }

    DeleteSummary {
        deleted_count,
        failed_count,
        total_freed_bytes,
        results,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    use tempfile::tempdir;

    use super::*;
    use crate::index::NodeKind;
    use crate::scan::scan_directory;

    #[test]
    fn rejects_root_and_protected_system_paths() {
        let mut index = ScanIndex::new(PathBuf::from("C:\\"));
        let win_id = index.add_node(0, "Windows", NodeKind::Dir, 0, 0);
        let page_id = index.add_node(0, "pagefile.sys", NodeKind::File, 1024, 0);
        index.finalize();

        let steam = SteamCatalog::default();
        let summary = delete_items_in_index(
            &mut index,
            &steam,
            &[0, win_id, page_id],
            DeleteMode::Permanent,
        );

        assert_eq!(summary.deleted_count, 0);
        assert_eq!(summary.failed_count, 3);
        assert_eq!(summary.total_freed_bytes, 0);
        assert!(summary.results.iter().all(|r| !r.ok));
    }

    #[test]
    fn permanent_delete_in_tempdir_removes_file_and_updates_index_sizes() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path();
        fs::create_dir_all(root.join("sub")).unwrap();
        let file_a = root.join("sub").join("borrar.bin");
        let file_b = root.join("sub").join("conservar.bin");
        fs::write(&file_a, vec![0u8; 4_000]).unwrap();
        fs::write(&file_b, vec![0u8; 1_500]).unwrap();

        let steam = SteamCatalog::default();
        let cancel = Arc::new(AtomicBool::new(false));
        let (mut index, stats) = scan_directory(root, cancel, &steam, &[], |_| {}).expect("scan");
        assert_eq!(stats.total_bytes, 5_500);

        let sub_id = index.children(0)[0];
        let borrar_id = index
            .children(sub_id)
            .into_iter()
            .find(|&id| index.node_name(id) == "borrar.bin")
            .expect("borrar.bin");

        let summary = delete_items_in_index(&mut index, &steam, &[borrar_id], DeleteMode::Permanent);
        assert_eq!(summary.deleted_count, 1);
        assert_eq!(summary.failed_count, 0);
        assert_eq!(summary.total_freed_bytes, 4_000);
        assert!(!file_a.exists());
        assert!(file_b.exists());

        // Los totales del índice se actualizan sin reescanear
        assert_eq!(index.root_size(), 1_500);
        assert_eq!(index.nodes[sub_id as usize].size, 1_500);
        assert_eq!(index.total_files, 1);
    }
}
