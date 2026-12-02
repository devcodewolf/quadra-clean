use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::Serialize;
use specta::Type;
use tauri::ipc::Channel;
use tauri::State;

use crate::delete::{self, DeleteMode, DeleteSummary};
use crate::drives::{self, DriveInfo};
use crate::index::{
    BreadcrumbItem, ChildrenPage, SearchQuery, SearchResponse, SortBy, SortDir, NONE_NODE,
};
use crate::layout::{self, TreemapRect};
use crate::rules::{self, steam::SteamCatalog};
use crate::scan::{self, ScanError, ScanEvent};
use crate::suggestions::{self, CleanupSuggestion};
use crate::AppState;

/// Hijo destacado dentro de una carpeta para el panel de detalles.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TopChild {
    pub id: u32,
    pub name: String,
    #[specta(type = specta_typescript::Number)]
    pub size: u64,
    pub is_dir: bool,
}

/// Información detallada y evaluación de seguridad de un nodo seleccionado.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NodeDetails {
    pub id: u32,
    pub name: String,
    pub path: String,
    #[specta(type = specta_typescript::Number)]
    pub size: u64,
    #[specta(type = specta_typescript::Number)]
    pub root_size: u64,
    pub files: u32,
    #[specta(type = specta_typescript::Number)]
    pub modified: u64,
    pub is_dir: bool,
    pub category: u8,
    pub safety: u8,
    pub safety_label: String,
    pub safety_reason: String,
    pub steam_appid: Option<String>,
    pub steam_name: Option<String>,
    pub top_children: Vec<TopChild>,
}

/// Distribución de bytes por categoría dentro de una carpeta.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CategoryShare {
    pub category: u8,
    #[specta(type = specta_typescript::Number)]
    pub bytes: u64,
}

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
    excluded_paths: Option<Vec<String>>,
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

    let cancel_flag = Arc::new(AtomicBool::new(false));
    {
        let mut active = state.cancel_flag.lock();
        if let Some(prev) = active.replace(Arc::clone(&cancel_flag)) {
            prev.store(true, Ordering::Relaxed);
        }
    }

    let index_slot = Arc::clone(&state.index);
    let steam_slot = Arc::clone(&state.steam);
    let excluded = excluded_paths.unwrap_or_default();

    std::thread::spawn(move || {
        // Descubrir juegos de Steam instalados una vez por escaneo.
        let catalog = SteamCatalog::discover();
        *steam_slot.write() = catalog.clone();

        let result = scan::scan_directory(
            &root,
            Arc::clone(&cancel_flag),
            &catalog,
            &excluded,
            |progress| {
                let _ = on_event.send(ScanEvent::Progress(progress));
            },
        );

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

/// Devuelve los detalles completos y la evaluación de seguridad de un nodo.
#[tauri::command]
#[specta::specta]
pub fn get_details(node_id: u32, state: State<'_, AppState>) -> Result<NodeDetails, String> {
    let guard = state.index.read();
    let index = guard
        .as_ref()
        .ok_or_else(|| "No hay ningún escaneo activo".to_string())?;
    let node = index
        .nodes
        .get(node_id as usize)
        .ok_or_else(|| format!("Nodo no encontrado: {node_id}"))?;

    let path = index.node_path(node_id);
    let steam = state.steam.read();
    let assess = rules::assess_path(&path, node.is_dir(), &steam);

    let mut top_children: Vec<TopChild> = Vec::new();
    let mut cur = node.first_child;
    while cur != NONE_NODE && top_children.len() < 4 {
        let child = &index.nodes[cur as usize];
        if !child.deleted && child.size > 0 {
            top_children.push(TopChild {
                id: cur,
                name: index.node_name(cur).to_string(),
                size: child.size,
                is_dir: child.is_dir(),
            });
        }
        cur = child.next_sibling;
    }

    Ok(NodeDetails {
        id: node_id,
        name: index.node_name(node_id).to_string(),
        path: path.to_string_lossy().into_owned(),
        size: node.size,
        root_size: index.root_size(),
        files: node.files,
        modified: node.modified,
        is_dir: node.is_dir(),
        category: node.category,
        safety: assess.level as u8,
        safety_label: assess.label.to_string(),
        safety_reason: assess.reason,
        steam_appid: assess.steam_appid,
        steam_name: assess.steam_name,
        top_children,
    })
}

/// Suma el espacio por categoría de los hijos directos de `node_id` para la barra superior.
#[tauri::command]
#[specta::specta]
pub fn get_category_breakdown(
    node_id: u32,
    state: State<'_, AppState>,
) -> Result<Vec<CategoryShare>, String> {
    let guard = state.index.read();
    let index = guard
        .as_ref()
        .ok_or_else(|| "No hay ningún escaneo activo".to_string())?;
    let parent = index
        .nodes
        .get(node_id as usize)
        .ok_or_else(|| format!("Nodo no encontrado: {node_id}"))?;

    let mut buckets = [0u64; 11];
    let mut cur = parent.first_child;
    while cur != NONE_NODE {
        let child = &index.nodes[cur as usize];
        if !child.deleted && child.size > 0 {
            let cat = (child.category as usize).min(10);
            buckets[cat] = buckets[cat].saturating_add(child.size);
        }
        cur = child.next_sibling;
    }

    let mut shares: Vec<CategoryShare> = buckets
        .into_iter()
        .enumerate()
        .filter(|(_, bytes)| *bytes > 0)
        .map(|(cat, bytes)| CategoryShare {
            category: cat as u8,
            bytes,
        })
        .collect();

    shares.sort_by_key(|a| std::cmp::Reverse(a.bytes));
    Ok(shares)
}

/// Abre el Explorador de Windows seleccionando el archivo o carpeta (solo lectura).
#[tauri::command]
#[specta::specta]
pub fn reveal_in_explorer(node_id: u32, state: State<'_, AppState>) -> Result<(), String> {
    let path = {
        let guard = state.index.read();
        let index = guard
            .as_ref()
            .ok_or_else(|| "No hay ningún escaneo activo".to_string())?;
        if index.nodes.get(node_id as usize).is_none() {
            return Err(format!("Nodo no encontrado: {node_id}"));
        }
        index.node_path(node_id)
    };

    #[cfg(windows)]
    {
        let arg = format!("/select,{}", path.to_string_lossy());
        Command::new("explorer.exe")
            .arg(arg)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el Explorador: {e}"))?;
    }

    #[cfg(not(windows))]
    {
        let _ = path;
    }

    Ok(())
}

/// Abre el diálogo de desinstalación oficial de Steam para un `appid` numérico.
#[tauri::command]
#[specta::specta]
pub fn open_steam_uninstall(appid: String) -> Result<(), String> {
    let trimmed = appid.trim();
    if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err("AppID de Steam no válido".to_string());
    }

    let url = format!("steam://uninstall/{trimmed}");
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn()
            .map_err(|e| format!("No se pudo abrir Steam: {e}"))?;
    }

    #[cfg(not(windows))]
    {
        let _ = url;
    }

    Ok(())
}

/// Busca archivos y carpetas en el índice en un hilo aparte para no bloquear la interfaz.
#[tauri::command]
#[specta::specta]
pub async fn search(
    query: SearchQuery,
    state: State<'_, AppState>,
) -> Result<SearchResponse, String> {
    let index_arc = Arc::clone(&state.index);

    tauri::async_runtime::spawn_blocking(move || {
        let guard = index_arc.read();
        let index = guard
            .as_ref()
            .ok_or_else(|| "No hay ningún escaneo activo".to_string())?;
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());

        Ok(index.search(&query, now_secs))
    })
    .await
    .map_err(|e| format!("Error al ejecutar la búsqueda: {e}"))?
}

/// Borra los elementos seleccionados (papelera por defecto o definitivo) tras validar
/// todas las protecciones de seguridad en Rust, actualizando los totales en memoria.
#[tauri::command]
#[specta::specta]
pub async fn delete_items(
    node_ids: Vec<u32>,
    mode: DeleteMode,
    state: State<'_, AppState>,
) -> Result<DeleteSummary, String> {
    let index_arc = Arc::clone(&state.index);
    let steam_arc = Arc::clone(&state.steam);

    tauri::async_runtime::spawn_blocking(move || {
        let mut index_guard = index_arc.write();
        let index = index_guard
            .as_mut()
            .ok_or_else(|| "No hay ningún escaneo activo".to_string())?;
        let steam_guard = steam_arc.read();
        Ok(delete::delete_items_in_index(
            index,
            &steam_guard,
            &node_ids,
            mode,
        ))
    })
    .await
    .map_err(|e| format!("Error al ejecutar el borrado: {e}"))?
}

/// Analiza el índice en memoria y devuelve grupos de limpieza sugerida sin bloquear la UI.
#[tauri::command]
#[specta::specta]
pub async fn get_suggestions(
    state: State<'_, AppState>,
) -> Result<Vec<CleanupSuggestion>, String> {
    let index_arc = Arc::clone(&state.index);

    tauri::async_runtime::spawn_blocking(move || {
        let guard = index_arc.read();
        let index = guard
            .as_ref()
            .ok_or_else(|| "No hay ningún escaneo activo".to_string())?;
        Ok(suggestions::compute_suggestions(index))
    })
    .await
    .map_err(|e| format!("Error al calcular sugerencias: {e}"))?
}
