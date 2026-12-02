use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use specta::Type;

use crate::index::{ScanIndex, NONE_NODE};
use crate::rules::{self, Category, SafetyLevel};

const NINETY_DAYS_SECS: u64 = 90 * 24 * 60 * 60;
const MAX_ITEMS_PER_SUGGESTION: usize = 500;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionNodeItem {
    pub node_id: u32,
    pub name: String,
    pub path: String,
    #[specta(type = specta_typescript::Number)]
    pub size: u64,
    pub files: u32,
    pub is_dir: bool,
    pub category: u8,
    pub safety: u8,
    pub safety_reason: String,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CleanupSuggestion {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub category: u8,
    pub safety: u8,
    #[specta(type = specta_typescript::Number)]
    pub total_bytes: u64,
    pub item_count: u32,
    pub can_add_to_basket: bool,
    pub items: Vec<SuggestionNodeItem>,
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn is_installer_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    let Some(dot) = lower.rfind('.') else {
        return false;
    };
    matches!(
        &lower[dot + 1..],
        "exe" | "msi" | "msix" | "appx" | "iso" | "cab"
    )
}

fn is_downloads_dir_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("downloads") || name.eq_ignore_ascii_case("descargas")
}

/// Detecta si una carpeta (por su ruta completa) es un directorio raíz de caché o temporales
/// conocido, evitando marcar subcarpetas arbitrarias (por ejemplo dentro de `%TEMP%\quadra-fixture`).
fn is_known_cache_or_temp_root(path: &Path) -> bool {
    let comps: Vec<String> = path
        .to_string_lossy()
        .replace('/', "\\")
        .split('\\')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .collect();

    let Some(last) = comps.last().map(String::as_str) else {
        return false;
    };
    let len = comps.len();

    // C:\Windows\Temp o C:\Users\<u\>\AppData\Local\Temp
    if last == "temp" {
        if len >= 2 && comps[len - 2] == "windows" {
            return true;
        }
        if len >= 3 && comps[len - 2] == "local" && comps[len - 3] == "appdata" {
            return true;
        }
    }

    let joined = comps.join("\\");

    // Cachés de navegadores Chromium (Chrome, Edge, Brave)
    let is_chromium = joined.contains("\\google\\chrome\\user data\\")
        || joined.contains("\\microsoft\\edge\\user data\\")
        || joined.contains("\\bravesoftware\\brave-browser\\user data\\");
    if is_chromium
        && matches!(
            last,
            "cache" | "code cache" | "gpucache" | "dawnwebgpucache" | "shadercache"
        )
    {
        return true;
    }

    // Caché de Firefox
    if joined.contains("\\mozilla\\firefox\\profiles\\") && last == "cache2" {
        return true;
    }

    // Cachés de herramientas de desarrollo
    if matches!(last, "npm-cache" | "pnpm-store") {
        return true;
    }
    if last == "store" && len >= 2 && comps[len - 2] == "pnpm" {
        return true;
    }
    if last == "cache" && len >= 2 && matches!(comps[len - 2].as_str(), "pip" | "yarn") {
        return true;
    }
    if last == "caches" && len >= 2 && comps[len - 2] == ".gradle" {
        return true;
    }
    if last == "cache" && len >= 3 && comps[len - 2] == "registry" && comps[len - 3] == ".cargo" {
        return true;
    }

    false
}

fn has_package_json_child(index: &ScanIndex, dir_id: u32) -> bool {
    let parent = index.nodes[dir_id as usize].parent;
    if parent == NONE_NODE {
        return false;
    }
    let mut sibling = index.nodes[parent as usize].first_child;
    while sibling != NONE_NODE {
        let node = &index.nodes[sibling as usize];
        if !node.deleted
            && !node.is_dir()
            && index.node_name(sibling).eq_ignore_ascii_case("package.json")
        {
            return true;
        }
        sibling = node.next_sibling;
    }
    false
}

fn make_item(
    index: &ScanIndex,
    node_id: u32,
    category: Category,
    safety: SafetyLevel,
    safety_reason: &str,
) -> SuggestionNodeItem {
    let node = &index.nodes[node_id as usize];
    SuggestionNodeItem {
        node_id,
        name: index.node_name(node_id).to_string(),
        path: index.node_path(node_id).to_string_lossy().into_owned(),
        size: node.size,
        files: node.files,
        is_dir: node.is_dir(),
        category: category as u8,
        safety: safety as u8,
        safety_reason: safety_reason.to_string(),
    }
}

/// Analiza el índice en memoria y agrupa sugerencias seguras y útiles de limpieza.
pub fn compute_suggestions(index: &ScanIndex) -> Vec<CleanupSuggestion> {
    compute_suggestions_at(index, now_unix_secs())
}

fn compute_suggestions_at(index: &ScanIndex, now_secs: u64) -> Vec<CleanupSuggestion> {
    if index.nodes.is_empty() {
        return Vec::new();
    }

    let cutoff_90d = now_secs.saturating_sub(NINETY_DAYS_SECS);

    let mut node_modules_items: Vec<SuggestionNodeItem> = Vec::new();
    let mut cache_items: Vec<SuggestionNodeItem> = Vec::new();
    let mut installer_items: Vec<SuggestionNodeItem> = Vec::new();
    let mut old_download_items: Vec<SuggestionNodeItem> = Vec::new();
    let mut recycle_items: Vec<SuggestionNodeItem> = Vec::new();

    // Recorrido en profundidad iterativo desde los hijos de la raíz (nunca incluimos la raíz 0)
    // Estado en pila: (node_id, inside_downloads)
    let root_is_downloads = index
        .root_path
        .file_name()
        .is_some_and(|n| is_downloads_dir_name(&n.to_string_lossy()));

    let mut stack: Vec<(u32, bool)> = Vec::new();
    let mut child = index.nodes[0].first_child;
    while child != NONE_NODE {
        stack.push((child, root_is_downloads));
        child = index.nodes[child as usize].next_sibling;
    }

    while let Some((id, in_downloads)) = stack.pop() {
        let node = &index.nodes[id as usize];
        if node.deleted || node.size == 0 {
            continue;
        }

        let name = index.node_name(id);

        if node.is_dir() {
            // 1. Papelera de reciclaje
            if name.eq_ignore_ascii_case("$recycle.bin") {
                recycle_items.push(make_item(
                    index,
                    id,
                    Category::System,
                    SafetyLevel::Safe,
                    "Archivos ya borrados que siguen ocupando espacio hasta vaciar la papelera.",
                ));
                continue;
            }

            // 2. node_modules con package.json hermano (no descendemos para evitar anidados)
            if name.eq_ignore_ascii_case("node_modules") && has_package_json_child(index, id) {
                node_modules_items.push(make_item(
                    index,
                    id,
                    Category::Dev,
                    SafetyLevel::Safe,
                    "Dependencias de proyecto: se regeneran con npm/pnpm install.",
                ));
                continue;
            }

            // 3. Carpeta raíz de temporales o caché conocida
            let full_path = index.node_path(id);
            if is_known_cache_or_temp_root(&full_path) {
                cache_items.push(make_item(
                    index,
                    id,
                    Category::Cache,
                    SafetyLevel::Safe,
                    "Temporales o caché: el sistema y las apps los regeneran solos.",
                ));
                continue;
            }

            // Si estamos entrando en una carpeta crítica protegida (excepto Windows por Windows\Temp),
            // no hace falta buscar sugerencias dentro.
            if matches!(
                name.to_lowercase().as_str(),
                "winsxs" | "system32" | "syswow64" | "system volume information" | "recovery"
            ) {
                continue;
            }

            let child_in_downloads = in_downloads || is_downloads_dir_name(name);
            let mut sub = node.first_child;
            while sub != NONE_NODE {
                stack.push((sub, child_in_downloads));
                sub = index.nodes[sub as usize].next_sibling;
            }
        } else if in_downloads {
            // 4. Instaladores en Descargas
            if is_installer_file(name) {
                installer_items.push(make_item(
                    index,
                    id,
                    Category::Apps,
                    SafetyLevel::Safe,
                    "Instalador descargado: si ya instalaste el programa, puedes borrarlo.",
                ));
                continue;
            }

            // 5. Descargas antiguas (> 90 días sin modificar)
            if node.modified > 0 && node.modified <= cutoff_90d {
                old_download_items.push(make_item(
                    index,
                    id,
                    rules::category_for_file_name(name),
                    SafetyLevel::Care,
                    "Archivo en Descargas sin modificar en más de 90 días. Revisa si aún lo necesitas.",
                ));
            }
        }
    }

    let mut suggestions = Vec::new();

    if let Some(s) = build_group(
        "node_modules",
        "node_modules",
        |count| {
            if count == 1 {
                "En 1 proyecto · se regenera".to_string()
            } else {
                format!("En {count} proyectos · se regeneran")
            }
        },
        Category::Dev,
        SafetyLevel::Safe,
        true,
        node_modules_items,
    ) {
        suggestions.push(s);
    }

    if let Some(s) = build_group(
        "caches",
        "Temporales y cachés",
        |count| {
            if count == 1 {
                "1 carpeta temporal o caché".to_string()
            } else {
                format!("{count} carpetas temporales y cachés")
            }
        },
        Category::Cache,
        SafetyLevel::Safe,
        true,
        cache_items,
    ) {
        suggestions.push(s);
    }

    if let Some(s) = build_group(
        "installers",
        "Instaladores en Descargas",
        |count| {
            if count == 1 {
                "1 instalador (.exe, .msi, .iso…)".to_string()
            } else {
                format!("{count} instaladores (.exe, .msi, .iso…)")
            }
        },
        Category::Apps,
        SafetyLevel::Safe,
        true,
        installer_items,
    ) {
        suggestions.push(s);
    }

    if let Some(s) = build_group(
        "old_downloads",
        "Descargas antiguas",
        |count| {
            if count == 1 {
                "1 archivo sin modificar > 90 días".to_string()
            } else {
                format!("{count} archivos sin modificar > 90 días")
            }
        },
        Category::Archive,
        SafetyLevel::Care,
        true,
        old_download_items,
    ) {
        suggestions.push(s);
    }

    if let Some(s) = build_group(
        "recycle_bin",
        "Papelera de reciclaje",
        |_| "Ya borrado, aún ocupa espacio".to_string(),
        Category::System,
        SafetyLevel::Safe,
        false,
        recycle_items,
    ) {
        suggestions.push(s);
    }

    suggestions.sort_unstable_by_key(|a| std::cmp::Reverse(a.total_bytes));
    suggestions
}

fn build_group<F>(
    id: &str,
    title: &str,
    subtitle_fn: F,
    category: Category,
    safety: SafetyLevel,
    can_add_to_basket: bool,
    mut items: Vec<SuggestionNodeItem>,
) -> Option<CleanupSuggestion>
where
    F: FnOnce(u32) -> String,
{
    if items.is_empty() {
        return None;
    }

    items.sort_unstable_by_key(|a| std::cmp::Reverse(a.size));
    items.truncate(MAX_ITEMS_PER_SUGGESTION);

    let total_bytes: u64 = items.iter().map(|i| i.size).sum();
    if total_bytes == 0 {
        return None;
    }

    let item_count = items.len() as u32;
    Some(CleanupSuggestion {
        id: id.to_string(),
        title: title.to_string(),
        subtitle: subtitle_fn(item_count),
        category: category as u8,
        safety: safety as u8,
        total_bytes,
        item_count,
        can_add_to_basket,
        items,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::index::{NodeKind, ScanIndex};

    #[test]
    fn groups_node_modules_installers_old_downloads_and_recycle_bin() {
        let now: u64 = 1_800_000_000;
        let old_mtime: u64 = now - 120 * 24 * 60 * 60;
        let recent_mtime: u64 = now - 5 * 24 * 60 * 60;

        let mut index = ScanIndex::new(PathBuf::from(r"C:\Fixture"));
        let projects = index.add_node(0, "Proyectos", NodeKind::Dir, 0, recent_mtime);
        let app = index.add_node(projects, "mi-web", NodeKind::Dir, 0, recent_mtime);
        index.add_node(app, "package.json", NodeKind::File, 500, recent_mtime);
        let nm = index.add_node(app, "node_modules", NodeKind::Dir, 0, recent_mtime);
        index.add_node(nm, "big.js", NodeKind::File, 10_000, recent_mtime);

        let downloads = index.add_node(0, "Descargas", NodeKind::Dir, 0, recent_mtime);
        index.add_node(downloads, "setup.exe", NodeKind::File, 8_000, old_mtime);
        index.add_node(downloads, "viejo.zip", NodeKind::File, 6_000, old_mtime);
        index.add_node(downloads, "reciente.zip", NodeKind::File, 4_000, recent_mtime);

        let recycle = index.add_node(0, "$Recycle.Bin", NodeKind::Dir, 0, recent_mtime);
        index.add_node(recycle, "borrado.bin", NodeKind::File, 3_000, recent_mtime);

        index.finalize();

        let suggestions = compute_suggestions_at(&index, now);
        let ids: Vec<&str> = suggestions.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["node_modules", "installers", "old_downloads", "recycle_bin"]
        );

        assert_eq!(suggestions[0].total_bytes, 10_000);
        assert_eq!(suggestions[0].item_count, 1);
        assert!(suggestions[0].can_add_to_basket);

        // setup.exe va a installers y NO se duplica en old_downloads
        assert_eq!(suggestions[1].total_bytes, 8_000);
        assert_eq!(suggestions[2].total_bytes, 6_000);
        assert_eq!(suggestions[2].item_count, 1);

        // Papelera detectada pero sin añadir directo a cesta
        assert_eq!(suggestions[3].total_bytes, 3_000);
        assert!(!suggestions[3].can_add_to_basket);
    }
}
