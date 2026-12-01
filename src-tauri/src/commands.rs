use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::ipc::Channel;
use tauri::State;

use crate::drives::{self, DriveInfo};
use crate::index::{BreadcrumbItem, ChildrenPage, SortBy, SortDir};
use crate::layout::{self, TreemapRect};
use crate::scan::{self, ScanError, ScanEvent};
use crate::AppState;

/// Devuelve la lista de unidades montadas en el PC.
#[tauri::command]
#[specta::specta]
pub fn list_drives() -> Result<Vec<DriveInfo>, String> {
    drives::list_drives()
}

/// Inicia el escaneo en un hilo de fondo, emitiendo progreso cada ~100 ms por el canal.
#[tauri::command]
#[specta::specta]
pub fn start_scan(
    path: String,
    on_event: Channel<ScanEvent>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("La ruta de escaneo está vacía".to_string());
    }

    let root = PathBuf::from(trimmed);
    if !root.exists() {
        return Err(format!("La ruta no existe o no es accesible: {trimmed}"));
    }

    // Cancelar cualquier escaneo previo antes de iniciar uno nuevo.
    let cancel_flag = Arc::new(AtomicBool::new(false));
    {
        let mut active = state.cancel_flag.lock();
        if let Some(prev) = active.replace(Arc::clone(&cancel_flag)) {
            prev.store(true, Ordering::Relaxed);
        }
    }

    let index_slot = Arc::clone(&state.index);

    std::thread::spawn(move || {
        let result = scan::scan_directory(&root, Arc::clone(&cancel_flag), |progress| {
            let _ = on_event.send(ScanEvent::Progress(progress));
        });

        match result {
            Ok((new_index, stats)) => {
                *index_slot.write() = Some(new_index);
                let _ = on_event.send(ScanEvent::Finished(stats));
            }
            Err(ScanError::Cancelled) => {
                let _ = on_event.send(ScanEvent::Cancelled);
            }
            Err(err) => {
                let _ = on_event.send(ScanEvent::Error {
                    message: err.to_string(),
                });
            }
        }
    });

    Ok(())
}

/// Cancela el escaneo en curso (si lo hay) de forma inmediata.
#[tauri::command]
#[specta::specta]
pub fn cancel_scan(state: State<'_, AppState>) {
    if let Some(flag) = state.cancel_flag.lock().as_ref() {
        flag.store(true, Ordering::Relaxed);
    }
}

/// Devuelve una página de hijos directos de `node_id` desde el índice en memoria.
#[tauri::command]
#[specta::specta]
pub fn get_children(
    node_id: u32,
    offset: u32,
    limit: u32,
    sort_by: SortBy,
    sort_dir: SortDir,
    state: State<'_, AppState>,
) -> Result<ChildrenPage, String> {
    let guard = state.index.read();
    let index = guard
        .as_ref()
        .ok_or_else(|| "No hay ningún escaneo activo".to_string())?;

    index
        .get_children_page(node_id, offset, limit, sort_by, sort_dir)
        .ok_or_else(|| format!("Nodo no encontrado: {node_id}"))
}

/// Devuelve la ruta de migas de pan desde la raíz hasta `node_id`.
#[tauri::command]
#[specta::specta]
pub fn get_breadcrumbs(
    node_id: u32,
    state: State<'_, AppState>,
) -> Result<Vec<BreadcrumbItem>, String> {
    let guard = state.index.read();
    let index = guard
        .as_ref()
        .ok_or_else(|| "No hay ningún escaneo activo".to_string())?;

    Ok(index.get_breadcrumbs(node_id))
}

/// Calcula los rectángulos visibles del treemap para `node_id` dentro de `width × height`.
#[tauri::command]
#[specta::specta]
pub fn get_treemap(
    node_id: u32,
    width: f32,
    height: f32,
    max_depth: u8,
    min_px: f32,
    state: State<'_, AppState>,
) -> Result<Vec<TreemapRect>, String> {
    let guard = state.index.read();
    let index = guard
        .as_ref()
        .ok_or_else(|| "No hay ningún escaneo activo".to_string())?;

    layout::build_treemap(index, node_id, width, height, max_depth, min_px)
        .ok_or_else(|| format!("Nodo no encontrado: {node_id}"))
}
