pub mod steam;

use std::path::Path;

use crate::index::{ScanIndex, NONE_NODE};
use crate::rules::steam::SteamCatalog;

/// Categorías de archivo/carpeta (índices 0..=10 alineados con los tokens de DESIGN.md).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Apps = 0,
    Games = 1,
    System = 2,
    Video = 3,
    Cache = 4,
    Dev = 5,
    Archive = 6,
    Image = 7,
    Audio = 8,
    Docs = 9,
    Other = 10,
}

/// Niveles de seguridad de borrado (la fuente de verdad vive aquí en Rust).
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafetyLevel {
    Safe = 0,   // Sí
    Care = 1,   // Con cuidado
    Danger = 2, // No
}

#[derive(Debug, Clone)]
pub struct SafetyAssessment {
    pub level: SafetyLevel,
    pub label: &'static str,
    pub reason: String,
    pub steam_appid: Option<String>,
    pub steam_name: Option<String>,
}

/// Clasifica un archivo por su extensión en una de las 11 categorías de Quadra.
pub fn category_for_file_name(name: &str) -> Category {
    let lower = name.to_lowercase();
    let Some(dot) = lower.rfind('.') else {
        return Category::Other;
    };
    let ext = &lower[dot + 1..];

    match ext {
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "m4v" | "flv" | "ts" => Category::Video,
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "ico" | "tif" | "tiff"
        | "psd" | "heic" | "avif" | "raw" | "cr2" | "nef" => Category::Image,
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "wma" | "opus" => Category::Audio,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "md" | "rtf"
        | "csv" | "odt" | "ods" | "epub" => Category::Docs,
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "iso" | "cab" | "zst" => {
            Category::Archive
        }
        "exe" | "msi" | "dll" | "appx" | "msix" | "bat" | "cmd" | "ps1" | "jar" => Category::Apps,
        "sys" | "dmp" | "cat" | "mui" | "etl" | "evtx" | "reg" => Category::System,
        "rs" | "js" | "mjs" | "cjs" | "jsx" | "tsx" | "vue" | "py" | "java" | "c" | "cpp"
        | "h" | "hpp" | "cs" | "go" | "php" | "rb" | "html" | "css" | "scss" | "json"
        | "toml" | "yaml" | "yml" | "xml" | "sql" | "lock" | "map" | "wasm" | "rlib" => {
            Category::Dev
        }
        "tmp" | "temp" | "log" | "bak" | "cache" | "old" | "chk" => Category::Cache,
        _ => Category::Other,
    }
}

/// Clasifica una carpeta conocida por su nombre.
pub fn category_for_dir_name(name: &str) -> Option<Category> {
    let lower = name.to_lowercase();
    match lower.as_str() {
        "windows" | "system32" | "syswow64" | "winsxs" | "system volume information"
        | "$recycle.bin" | "recovery" | "boot" => Some(Category::System),
        "program files" | "program files (x86)" | "programdata" => Some(Category::Apps),
        "steam" | "steamlibrary" | "steamapps" | "epic games" | "games" | "juegos"
        | "riot games" | "xboxgames" => Some(Category::Games),
        "node_modules" | ".git" | ".cargo" | ".rustup" | ".vscode" | "target" | "dist"
        | "build" => Some(Category::Dev),
        "temp" | "tmp" | "cache" | "caches" | "cache2" | "code cache" | "gpucache"
        | "npm-cache" | "pnpm-store" | "appdata" => Some(Category::Cache),
        "videos" | "vídeos" | "movies" | "películas" => Some(Category::Video),
        "pictures" | "imágenes" | "imagenes" | "photos" | "fotos" => Some(Category::Image),
        "music" | "música" | "musica" | "audio" => Some(Category::Audio),
        "documents" | "documentos" => Some(Category::Docs),
        "downloads" | "descargas" => Some(Category::Archive),
        _ => None,
    }
}

fn normalized_components(path: &Path) -> Vec<String> {
    path.to_string_lossy()
        .replace('/', "\\")
        .split('\\')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .collect()
}

fn is_safe_node_modules(path: &Path, is_dir: bool) -> bool {
    if !is_dir {
        return false;
    }
    let is_nm = path
        .file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("node_modules"));
    if !is_nm {
        return false;
    }
    path.parent()
        .is_some_and(|parent| parent.join("package.json").exists())
}

fn is_browser_or_dev_cache(comps: &[String]) -> Option<&'static str> {
    let joined = comps.join("\\");
    if joined.contains("\\appdata\\local\\temp") || joined.ends_with("\\windows\\temp") {
        return Some("Archivos temporales de Windows: el sistema y las apps los regeneran solos.");
    }
    let is_chromium = joined.contains("\\google\\chrome\\user data\\")
        || joined.contains("\\microsoft\\edge\\user data\\")
        || joined.contains("\\bravesoftware\\brave-browser\\user data\\");
    if is_chromium
        && comps.iter().any(|c| {
            matches!(
                c.as_str(),
                "cache" | "code cache" | "gpucache" | "dawnwebgpucache" | "shadercache"
            )
        })
    {
        return Some("Caché del navegador: se vuelve a crear automáticamente al navegar.");
    }
    if joined.contains("\\mozilla\\firefox\\profiles\\") && comps.iter().any(|c| c == "cache2") {
        return Some("Caché de Firefox: se vuelve a crear automáticamente al navegar.");
    }
    if joined.contains("\\npm-cache")
        || joined.contains("\\pnpm\\store")
        || joined.contains("\\pnpm-store")
        || joined.contains("\\pip\\cache")
        || joined.contains("\\.gradle\\caches")
        || joined.contains("\\.cargo\\registry\\cache")
        || joined.contains("\\yarn\\cache")
    {
        return Some("Caché de paquetes de desarrollo: se descarga de nuevo si hace falta.");
    }
    None
}

/// Evalúa el nivel de seguridad de una ruta real y explica el motivo en español claro.
/// Esta misma función se usará en `delete.rs` (Fase 8) como protección definitiva.
pub fn assess_path(path: &Path, is_dir: bool, steam: &SteamCatalog) -> SafetyAssessment {
    let comps = normalized_components(path);

    // 1. Raíz de una unidad (ej. "C:\") -> No
    if comps.len() <= 1 {
        return SafetyAssessment {
            level: SafetyLevel::Danger,
            label: "No borrar · unidad completa",
            reason: "No se puede borrar la raíz de una unidad entera.".to_string(),
            steam_appid: None,
            steam_name: None,
        };
    }

    let first = comps[1].as_str();

    // 2. Papelera de reciclaje -> Sí (con aviso de vaciado definitivo)
    if first == "$recycle.bin" {
        return SafetyAssessment {
            level: SafetyLevel::Safe,
            label: "Seguro · vaciar es definitivo",
            reason: "Son archivos que ya borraste antes, pero siguen ocupando espacio hasta vaciar la papelera.".to_string(),
            steam_appid: None,
            steam_name: None,
        };
    }

    // 3. Excepción segura dentro de Windows: C:\Windows\Temp
    if first == "windows" && comps.get(2).map(String::as_str) == Some("temp") {
        return SafetyAssessment {
            level: SafetyLevel::Safe,
            label: "Seguro de borrar",
            reason: "Temporales de Windows: se vuelven a crear solos si el sistema los necesita."
                .to_string(),
            steam_appid: None,
            steam_name: None,
        };
    }

    // 4. Rutas críticas del sistema -> No
    if matches!(
        first,
        "windows"
            | "system volume information"
            | "$getcurrent"
            | "recovery"
            | "boot"
            | "config.msi"
            | "pagefile.sys"
            | "hiberfil.sys"
            | "swapfile.sys"
            | "dumpstack.log.tmp"
    ) {
        return SafetyAssessment {
            level: SafetyLevel::Danger,
            label: "Sistema · protegido",
            reason: "QuadraClean protege los archivos del sistema operativo. Para liberar espacio aquí usa el Liberador de espacio o Configuración de Windows.".to_string(),
            steam_appid: None,
            steam_name: None,
        };
    }

    // 5. Program Files / ProgramData (excepto juegos de Steam dentro de Program Files)
    if matches!(first, "program files" | "program files (x86)" | "programdata") {
        if let Some(game) = steam.find_game_for_path(path) {
            return SafetyAssessment {
                level: SafetyLevel::Care,
                label: "Con cuidado · juego de Steam",
                reason: format!(
                    "\"{}\" está instalado en Steam. Si borras la carpeta a mano, Steam seguirá creyendo que está instalado. Lo correcto es usar \"Desinstalar en Steam\".",
                    game.name
                ),
                steam_appid: Some(game.appid.clone()),
                steam_name: Some(game.name.clone()),
            };
        }

        return SafetyAssessment {
            level: SafetyLevel::Danger,
            label: "Programas · protegido",
            reason: "Contiene aplicaciones instaladas. Para quitarlas de forma limpia usa Configuración → Aplicaciones de Windows.".to_string(),
            steam_appid: None,
            steam_name: None,
        };
    }

    // 6. Carpeta Users entera, perfil de usuario entero o AppData entero -> No
    if first == "users" {
        if comps.len() == 2 {
            return SafetyAssessment {
                level: SafetyLevel::Danger,
                label: "Carpetas de usuario · protegido",
                reason: "Contiene los perfiles de todos los usuarios del PC. Entra dentro y limpia solo carpetas concretas.".to_string(),
                steam_appid: None,
                steam_name: None,
            };
        }
        if comps.len() == 3 {
            return SafetyAssessment {
                level: SafetyLevel::Danger,
                label: "Perfil de usuario · protegido",
                reason: "No conviene borrar tu carpeta de usuario entera. Entra dentro para revisar Vídeos, Descargas o temporales.".to_string(),
                steam_appid: None,
                steam_name: None,
            };
        }
        let is_appdata_root = comps.get(3).map(String::as_str) == Some("appdata")
            && (comps.len() == 4
                || (comps.len() == 5
                    && matches!(comps[4].as_str(), "local" | "roaming" | "locallow")));
        if is_appdata_root {
            return SafetyAssessment {
                level: SafetyLevel::Danger,
                label: "AppData · protegido",
                reason: "Guarda la configuración y datos de tus programas. Limpia solo sus subcarpetas de caché o temporales, nunca AppData entera.".to_string(),
                steam_appid: None,
                steam_name: None,
            };
        }
    }

    // 7. Temporales y cachés conocidas -> Sí
    if let Some(cache_reason) = is_browser_or_dev_cache(&comps) {
        return SafetyAssessment {
            level: SafetyLevel::Safe,
            label: "Seguro de borrar",
            reason: cache_reason.to_string(),
            steam_appid: None,
            steam_name: None,
        };
    }

    // 8. node_modules con package.json al lado -> Sí
    if is_safe_node_modules(path, is_dir) {
        return SafetyAssessment {
            level: SafetyLevel::Safe,
            label: "Seguro de borrar",
            reason: "Dependencias de Node.js junto a un package.json: se regeneran fácilmente con npm/pnpm install cuando retomes el proyecto.".to_string(),
            steam_appid: None,
            steam_name: None,
        };
    }

    // 9. Juegos de Steam en cualquier unidad -> Con cuidado
    if let Some(game) = steam.find_game_for_path(path) {
        return SafetyAssessment {
            level: SafetyLevel::Care,
            label: "Con cuidado · juego de Steam",
            reason: format!(
                "\"{}\" es un juego instalado en Steam. Usa \"Desinstalar en Steam\" para quitarlo limpiamente.",
                game.name
            ),
            steam_appid: Some(game.appid.clone()),
            steam_name: Some(game.name.clone()),
        };
    }

    // 10. Por defecto -> Con cuidado
    SafetyAssessment {
        level: SafetyLevel::Care,
        label: "Revisa antes de borrar",
        reason: if is_dir {
            "Carpeta personal o de proyecto. Comprueba su contenido antes de enviarla a la papelera."
                .to_string()
        } else {
            "Archivo personal. Asegúrate de que no lo necesitas antes de enviarlo a la papelera."
                .to_string()
        },
        steam_appid: None,
        steam_name: None,
    }
}

/// Rellena `category` y `safety` en todos los nodos del índice tras `finalize()`.
/// Optimizado para millones de nodos: propaga estados conocidos hacia abajo sin
/// construir rutas completas para cada archivo.
pub fn classify_index(index: &mut ScanIndex, steam: &SteamCatalog) {
    let len = index.nodes.len();
    if len == 0 {
        return;
    }

    // 1. Clasificar categorías de abajo arriba (hojas primero, carpetas heredan o usan nombre conocido)
    for id in (0..len).rev() {
        let is_dir = index.nodes[id].is_dir();
        if !is_dir {
            let cat = category_for_file_name(index.node_name(id as u32));
            index.nodes[id].category = cat as u8;
            continue;
        }

        if let Some(named_cat) = category_for_dir_name(index.node_name(id as u32)) {
            index.nodes[id].category = named_cat as u8;
            continue;
        }

        // Heredar la categoría del hijo más grande (el primero de la lista ordenada).
        let first = index.nodes[id].first_child;
        if first != NONE_NODE {
            index.nodes[id].category = index.nodes[first as usize].category;
        } else {
            index.nodes[id].category = Category::Other as u8;
        }
    }

    // 2. Clasificar seguridad de arriba abajo (padres siempre tienen índice < hijos).
    let root_assess = assess_path(&index.root_path, true, steam);
    index.nodes[0].safety = root_assess.level as u8;

    let mut depth_of = vec![0u16; len];
    for id in 1..len {
        let parent = index.nodes[id].parent as usize;
        let depth = depth_of[parent].saturating_add(1);
        depth_of[id] = depth;

        let parent_safety = index.nodes[parent].safety;
        let is_dir = index.nodes[id].is_dir();
        let name_lower = index.node_name(id as u32).to_lowercase();

        // Si el padre ya es Safe (ej. dentro de Temp o node_modules), heredar Safe rápido.
        if parent_safety == SafetyLevel::Safe as u8 {
            index.nodes[id].safety = SafetyLevel::Safe as u8;
            continue;
        }

        // Evaluar con ruta completa solo en niveles superficiales o carpetas clave de reglas.
        let needs_full_check = depth <= 5
            || (is_dir
                && matches!(
                    name_lower.as_str(),
                    "node_modules"
                        | "temp"
                        | "cache"
                        | "cache2"
                        | "code cache"
                        | "gpucache"
                        | "npm-cache"
                        | "pnpm-store"
                ));

        if needs_full_check {
            let full_path = index.node_path(id as u32);
            let assess = assess_path(&full_path, is_dir, steam);
            index.nodes[id].safety = assess.level as u8;
            if assess.steam_appid.is_some() {
                index.nodes[id].category = Category::Games as u8;
            }
        } else if parent_safety == SafetyLevel::Danger as u8 {
            index.nodes[id].safety = SafetyLevel::Danger as u8;
        } else {
            index.nodes[id].safety = SafetyLevel::Care as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use tempfile::tempdir;

    use super::*;
    use crate::rules::steam::SteamGame;

    #[test]
    fn table_rules_for_windows_paths() {
        let mut steam = SteamCatalog::default();
        steam.insert(SteamGame {
            appid: "1091500".to_string(),
            name: "Cyberpunk 2077".to_string(),
            install_dir: PathBuf::from("D:\\SteamLibrary\\steamapps\\common\\Cyberpunk 2077"),
        });

        let cases: Vec<(&str, bool, SafetyLevel)> = vec![
            ("C:\\", true, SafetyLevel::Danger),
            ("C:\\Windows", true, SafetyLevel::Danger),
            ("C:\\Windows\\System32", true, SafetyLevel::Danger),
            ("C:\\Windows\\Temp", true, SafetyLevel::Safe),
            ("C:\\Program Files", true, SafetyLevel::Danger),
            ("C:\\Program Files (x86)\\SomeApp", true, SafetyLevel::Danger),
            ("C:\\ProgramData", true, SafetyLevel::Danger),
            ("C:\\pagefile.sys", false, SafetyLevel::Danger),
            ("C:\\hiberfil.sys", false, SafetyLevel::Danger),
            ("C:\\System Volume Information", true, SafetyLevel::Danger),
            ("C:\\Users", true, SafetyLevel::Danger),
            ("C:\\Users\\Raul", true, SafetyLevel::Danger),
            ("C:\\Users\\Raul\\AppData", true, SafetyLevel::Danger),
            ("C:\\Users\\Raul\\AppData\\Local", true, SafetyLevel::Danger),
            ("C:\\Users\\Raul\\AppData\\Local\\Temp", true, SafetyLevel::Safe),
            ("C:\\Users\\Raul\\AppData\\Local\\Temp\\foo.tmp", false, SafetyLevel::Safe),
            ("C:\\Users\\Raul\\AppData\\Local\\Google\\Chrome\\User Data\\Default\\Cache", true, SafetyLevel::Safe),
            ("C:\\$Recycle.Bin", true, SafetyLevel::Safe),
            ("C:\\Users\\Raul\\Videos\\vacaciones.mp4", false, SafetyLevel::Care),
            ("D:\\SteamLibrary\\steamapps\\common\\Cyberpunk 2077", true, SafetyLevel::Care),
        ];

        for (raw_path, is_dir, expected) in cases {
            let res = assess_path(Path::new(raw_path), is_dir, &steam);
            assert_eq!(
                res.level, expected,
                "Ruta {raw_path} esperaba {:?} pero devolvió {:?}",
                expected, res.level
            );
        }

        let cp = assess_path(
            Path::new("D:\\SteamLibrary\\steamapps\\common\\Cyberpunk 2077"),
            true,
            &steam,
        );
        assert_eq!(cp.steam_appid.as_deref(), Some("1091500"));
    }

    #[test]
    fn node_modules_is_safe_only_with_package_json_sibling() {
        let dir = tempdir().unwrap();

        // Con package.json al lado -> true
        let proj_with = dir.path().join("proj-a");
        let nm_with = proj_with.join("node_modules");
        fs::create_dir_all(&nm_with).unwrap();
        fs::write(proj_with.join("package.json"), "{}").unwrap();
        assert!(is_safe_node_modules(&nm_with, true));

        // Sin package.json -> false
        let nm_without = dir.path().join("proj-b").join("node_modules");
        fs::create_dir_all(&nm_without).unwrap();
        assert!(!is_safe_node_modules(&nm_without, true));
    }

    #[test]
    fn file_extensions_map_to_expected_categories() {
        assert_eq!(category_for_file_name("pelicula.MP4"), Category::Video);
        assert_eq!(category_for_file_name("foto.png"), Category::Image);
        assert_eq!(category_for_file_name("cancion.flac"), Category::Audio);
        assert_eq!(category_for_file_name("contrato.pdf"), Category::Docs);
        assert_eq!(category_for_file_name("backup.7z"), Category::Archive);
        assert_eq!(category_for_file_name("setup.exe"), Category::Apps);
        assert_eq!(category_for_file_name("main.rs"), Category::Dev);
        assert_eq!(category_for_file_name("debug.log"), Category::Cache);
    }
}
