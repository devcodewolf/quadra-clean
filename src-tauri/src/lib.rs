mod commands;
pub mod delete;
mod drives;
pub mod index;
pub mod layout;
pub mod rules;
pub mod scan;
pub mod suggestions;

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use parking_lot::{Mutex, RwLock};
#[cfg(any(debug_assertions, test))]
use specta_typescript::Typescript;
use tauri_specta::{collect_commands, Builder};

use crate::index::ScanIndex;
use crate::rules::steam::SteamCatalog;

/// Estado global de la aplicación gestionado por Tauri.
/// Guarda el índice activo tras un `RwLock`, el catálogo de Steam y la señal de cancelación.
#[derive(Default)]
pub struct AppState {
    pub index: Arc<RwLock<Option<ScanIndex>>>,
    pub steam: Arc<RwLock<SteamCatalog>>,
    pub cancel_flag: Mutex<Option<Arc<AtomicBool>>>,
}

fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new().commands(collect_commands![
        commands::list_drives,
        commands::start_scan,
        commands::cancel_scan,
        commands::get_children,
        commands::get_breadcrumbs,
        commands::get_treemap,
        commands::get_details,
        commands::get_category_breakdown,
        commands::reveal_in_explorer,
        commands::open_steam_uninstall,
        commands::search,
        commands::delete_items,
        commands::get_suggestions,
    ])
}

#[cfg(any(debug_assertions, test))]
fn export_ts_bindings(builder: &Builder<tauri::Wry>) {
    builder
        .export(Typescript::default(), "../src/lib/bindings.ts")
        .expect("No se pudieron exportar los tipos TypeScript con tauri-specta");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();

    #[cfg(debug_assertions)]
    export_ts_bindings(&builder);

    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_typescript_bindings() {
        let builder = specta_builder();
        export_ts_bindings(&builder);
    }
}
