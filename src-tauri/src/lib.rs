mod commands;
mod drives;
pub mod index;
pub mod scan;

use specta_typescript::Typescript;
use tauri_specta::{collect_commands, Builder};

fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new().commands(collect_commands![commands::list_drives])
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
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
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
