use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use keyvalues_parser::Vdf;

/// Información básica de un juego instalado en Steam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamGame {
    pub appid: String,
    pub name: String,
    pub install_dir: PathBuf,
}

/// Catálogo en memoria de juegos de Steam detectados en el PC.
#[derive(Debug, Default, Clone)]
pub struct SteamCatalog {
    /// Ruta normalizada en minúsculas -> juego.
    by_path: HashMap<String, SteamGame>,
}

fn normalize_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

impl SteamCatalog {
    /// Detecta automáticamente las bibliotecas y juegos de Steam instalados en Windows (solo lectura).
    pub fn discover() -> Self {
        let mut catalog = Self::default();
        let candidate_roots = [
            PathBuf::from("C:\\Program Files (x86)\\Steam"),
            PathBuf::from("C:\\Program Files\\Steam"),
        ];

        let mut library_paths: Vec<PathBuf> = Vec::new();

        for root in candidate_roots {
            if !root.exists() {
                continue;
            }
            library_paths.push(root.clone());

            let vdf_path = root.join("steamapps").join("libraryfolders.vdf");
            if let Ok(content) = fs::read_to_string(&vdf_path) {
                for extra in parse_library_folders_vdf(&content) {
                    if !library_paths.iter().any(|p| normalize_key(p) == normalize_key(&extra)) {
                        library_paths.push(extra);
                    }
                }
            }
        }

        for lib in library_paths {
            catalog.scan_library(&lib);
        }

        catalog
    }

    /// Escanea una carpeta de biblioteca de Steam (que contiene `steamapps/appmanifest_*.acf`).
    pub fn scan_library(&mut self, library_root: &Path) {
        let steamapps = library_root.join("steamapps");
        let Ok(entries) = fs::read_dir(&steamapps) else {
            return;
        };

        let common_dir = steamapps.join("common");

        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let name_str = file_name.to_string_lossy();
            if !name_str.starts_with("appmanifest_") || !name_str.ends_with(".acf") {
                continue;
            }
            let Ok(content) = fs::read_to_string(entry.path()) else {
                continue;
            };
            let Some((appid, game_name, installdir)) = parse_appmanifest_acf(&content) else {
                continue;
            };
            let full_install_dir = common_dir.join(&installdir);
            let key = normalize_key(&full_install_dir);
            self.by_path.insert(
                key,
                SteamGame {
                    appid,
                    name: game_name,
                    install_dir: full_install_dir,
                },
            );
        }
    }

    /// Inserta manualmente un juego (útil para tests unitarios).
    #[cfg(test)]
    pub fn insert(&mut self, game: SteamGame) {
        let key = normalize_key(&game.install_dir);
        self.by_path.insert(key, game);
    }

    /// Busca si `path` corresponde a la carpeta de un juego de Steam o está dentro de uno.
    pub fn find_game_for_path(&self, path: &Path) -> Option<&SteamGame> {
        if self.by_path.is_empty() {
            return None;
        }
        let mut cur = Some(path);
        while let Some(p) = cur {
            let key = normalize_key(p);
            if let Some(game) = self.by_path.get(&key) {
                return Some(game);
            }
            cur = p.parent();
        }
        None
    }
}

/// Extrae todas las rutas `"path"` de `libraryfolders.vdf`.
pub fn parse_library_folders_vdf(content: &str) -> Vec<PathBuf> {
    let Ok(vdf) = keyvalues_parser::parse(content).map(Vdf::from) else {
        return Vec::new();
    };
    let Some(root_obj) = vdf.value.get_obj() else {
        return Vec::new();
    };

    let mut paths = Vec::new();
    for values in root_obj.values() {
        for val in values {
            let Some(entry_obj) = val.get_obj() else {
                continue;
            };
            if let Some(raw_path) = entry_obj
                .get("path")
                .and_then(|v| v.first())
                .and_then(|v| v.get_str())
            {
                let unescaped = raw_path.replace("\\\\", "\\");
                if !unescaped.is_empty() {
                    paths.push(PathBuf::from(unescaped));
                }
            }
        }
    }
    paths
}

/// Extrae `(appid, name, installdir)` de un archivo `appmanifest_*.acf`.
pub fn parse_appmanifest_acf(content: &str) -> Option<(String, String, String)> {
    let vdf = keyvalues_parser::parse(content).map(Vdf::from).ok()?;
    let obj = vdf.value.get_obj()?;

    let appid = obj.get("appid")?.first()?.get_str()?.trim().to_string();
    let name = obj.get("name")?.first()?.get_str()?.trim().to_string();
    let installdir = obj.get("installdir")?.first()?.get_str()?.trim().to_string();

    if appid.is_empty() || installdir.is_empty() {
        return None;
    }

    Some((appid, name, installdir))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_libraryfolders_vdf() {
        let sample = r#"
"libraryfolders"
{
    "0"
    {
        "path" "C:\\Program Files (x86)\\Steam"
    }
    "1"
    {
        "path" "D:\\SteamLibrary"
    }
}
"#;
        let libs = parse_library_folders_vdf(sample);
        assert_eq!(libs.len(), 2);
        assert!(libs.iter().any(|p| p == &PathBuf::from("C:\\Program Files (x86)\\Steam")));
        assert!(libs.iter().any(|p| p == &PathBuf::from("D:\\SteamLibrary")));
    }

    #[test]
    fn parses_appmanifest_acf_and_matches_game_path() {
        let dir = tempdir().unwrap();
        let steamapps = dir.path().join("steamapps");
        let game_dir = steamapps.join("common").join("Cyberpunk 2077");
        fs::create_dir_all(&game_dir).unwrap();

        let acf = r#"
"AppState"
{
    "appid" "1091500"
    "name" "Cyberpunk 2077"
    "installdir" "Cyberpunk 2077"
}
"#;
        fs::write(steamapps.join("appmanifest_1091500.acf"), acf).unwrap();

        let mut catalog = SteamCatalog::default();
        catalog.scan_library(dir.path());

        let found = catalog.find_game_for_path(&game_dir).expect("game found");
        assert_eq!(found.appid, "1091500");
        assert_eq!(found.name, "Cyberpunk 2077");

        // También debe detectar subcarpetas dentro del juego
        let sub = game_dir.join("archive").join("pc");
        let found_sub = catalog.find_game_for_path(&sub).expect("sub found");
        assert_eq!(found_sub.appid, "1091500");
    }
}
