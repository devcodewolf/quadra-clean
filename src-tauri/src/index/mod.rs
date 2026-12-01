use std::path::PathBuf;

use lasso::{Rodeo, Spur};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Centinela para indicar ausencia de nodo (padre de raíz, sin hijos o fin de hermanos).
pub const NONE_NODE: u32 = u32::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SortBy {
    Size,
    Name,
    Modified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SortDir {
    Desc,
    Asc,
}

/// Resumen de un hijo devuelto al frontend para la vista de árbol.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChildNode {
    pub id: u32,
    pub parent_id: u32,
    pub name: String,
    pub is_dir: bool,
    pub has_children: bool,
    #[specta(type = specta_typescript::Number)]
    pub size: u64,
    pub files: u32,
    #[specta(type = specta_typescript::Number)]
    pub modified: u64,
    pub category: u8,
    pub safety: u8,
}

/// Página de hijos directos de una carpeta.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ChildrenPage {
    pub parent_id: u32,
    #[specta(type = specta_typescript::Number)]
    pub parent_size: u64,
    pub total_count: u32,
    pub items: Vec<ChildNode>,
}

/// Elemento de la barra de ruta (migas de pan).
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BreadcrumbItem {
    pub id: u32,
    pub name: String,
}

/// Filtros de búsqueda sobre el índice en memoria.
#[derive(Debug, Clone, Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub text: String,
    pub extension: Option<String>,
    #[specta(type = specta_typescript::Number)]
    pub min_bytes: u64,
    pub older_than_days: u32,
    pub files_only: bool,
    pub limit: u32,
}

/// Resultado individual devuelto por `search`.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchResultItem {
    pub id: u32,
    pub parent_id: u32,
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    #[specta(type = specta_typescript::Number)]
    pub size: u64,
    pub files: u32,
    #[specta(type = specta_typescript::Number)]
    pub modified: u64,
    pub category: u8,
    pub safety: u8,
}

/// Respuesta completa de una búsqueda sobre el índice.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub total_matches: u32,
    #[specta(type = specta_typescript::Number)]
    pub duration_ms: u64,
    pub items: Vec<SearchResultItem>,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    File = 0,
    Dir = 1,
}

/// Nodo compacto en memoria (40 bytes exactos, sin padding desperdiciado).
#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub size: u64,
    pub modified: u64,
    pub parent: u32,
    pub first_child: u32,
    pub next_sibling: u32,
    pub files: u32,
    pub name: Spur,
    pub kind: u8,
    pub category: u8,
    pub safety: u8,
    pub deleted: bool,
}

impl Node {
    pub fn is_dir(&self) -> bool {
        self.kind == NodeKind::Dir as u8
    }
}

/// Índice en memoria del árbol de archivos escaneado.
pub struct ScanIndex {
    pub root_path: PathBuf,
    pub nodes: Vec<Node>,
    pub interner: Rodeo,
    pub inaccessible_folders: u32,
    pub total_files: u32,
    pub total_dirs: u32,
}

impl ScanIndex {
    /// Crea un índice vacío con la carpeta raíz en el índice `0`.
    pub fn new(root_path: PathBuf) -> Self {
        let mut interner = Rodeo::default();
        let root_label = root_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| root_path.to_string_lossy().into_owned());

        let root_spur = interner.get_or_intern(&root_label);
        let root_node = Node {
            size: 0,
            modified: 0,
            parent: NONE_NODE,
            first_child: NONE_NODE,
            next_sibling: NONE_NODE,
            files: 0,
            name: root_spur,
            kind: NodeKind::Dir as u8,
            category: 0,
            safety: 0,
            deleted: false,
        };

        Self {
            root_path,
            nodes: vec![root_node],
            interner,
            inaccessible_folders: 0,
            total_files: 0,
            total_dirs: 1,
        }
    }

    /// Inserta un nodo hijo bajo `parent`. Requiere que `parent` ya exista en el índice.
    pub fn add_node(
        &mut self,
        parent: u32,
        name: &str,
        kind: NodeKind,
        size: u64,
        modified: u64,
    ) -> u32 {
        let id = self.nodes.len() as u32;
        let name_spur = self.interner.get_or_intern(name);

        let prev_first = self.nodes[parent as usize].first_child;
        let files = match kind {
            NodeKind::File => {
                self.total_files = self.total_files.saturating_add(1);
                1
            }
            NodeKind::Dir => {
                self.total_dirs = self.total_dirs.saturating_add(1);
                0
            }
        };

        let node = Node {
            size: if kind == NodeKind::File { size } else { 0 },
            modified,
            parent,
            first_child: NONE_NODE,
            next_sibling: prev_first,
            files,
            name: name_spur,
            kind: kind as u8,
            category: 0,
            safety: 0,
            deleted: false,
        };

        self.nodes.push(node);
        self.nodes[parent as usize].first_child = id;
        id
    }

    /// Suma tamaños y conteo de archivos de abajo arriba y ordena los hijos de cada carpeta
    /// por tamaño descendente (y nombre ascendente en empate).
    pub fn finalize(&mut self) {
        // Al insertarse siempre los padres antes que sus hijos, recorrer en inverso es O(N)
        // y evita recursión profunda.
        for id in (1..self.nodes.len()).rev() {
            let parent = self.nodes[id].parent;
            if parent == NONE_NODE {
                continue;
            }
            let child_size = self.nodes[id].size;
            let child_files = self.nodes[id].files;
            let child_modified = self.nodes[id].modified;

            let parent_node = &mut self.nodes[parent as usize];
            parent_node.size = parent_node.size.saturating_add(child_size);
            parent_node.files = parent_node.files.saturating_add(child_files);
            if child_modified > parent_node.modified {
                parent_node.modified = child_modified;
            }
        }

        // Ordenar hijos de cada directorio de mayor a menor tamaño.
        let mut scratch: Vec<u32> = Vec::new();
        for dir_id in 0..self.nodes.len() {
            if !self.nodes[dir_id].is_dir() {
                continue;
            }
            let first = self.nodes[dir_id].first_child;
            if first == NONE_NODE || self.nodes[first as usize].next_sibling == NONE_NODE {
                continue;
            }

            scratch.clear();
            let mut cur = first;
            while cur != NONE_NODE {
                scratch.push(cur);
                cur = self.nodes[cur as usize].next_sibling;
            }

            scratch.sort_unstable_by(|&a, &b| {
                let na = &self.nodes[a as usize];
                let nb = &self.nodes[b as usize];
                nb.size.cmp(&na.size).then_with(|| {
                    self.interner
                        .resolve(&na.name)
                        .cmp(self.interner.resolve(&nb.name))
                })
            });

            self.nodes[dir_id].first_child = scratch[0];
            for pair in scratch.windows(2) {
                self.nodes[pair[0] as usize].next_sibling = pair[1];
            }
            if let Some(&last) = scratch.last() {
                self.nodes[last as usize].next_sibling = NONE_NODE;
            }
        }
    }

    pub fn root_size(&self) -> u64 {
        self.nodes.first().map_or(0, |n| n.size)
    }

    pub fn node_name(&self, id: u32) -> &str {
        let spur = self.nodes[id as usize].name;
        self.interner.resolve(&spur)
    }

    /// Reconstruye la ruta completa en disco subiendo por los padres hasta la raíz.
    pub fn node_path(&self, id: u32) -> PathBuf {
        if id == 0 {
            return self.root_path.clone();
        }

        let mut segments: Vec<&str> = Vec::new();
        let mut cur = id;
        while cur != 0 && cur != NONE_NODE {
            segments.push(self.node_name(cur));
            cur = self.nodes[cur as usize].parent;
        }

        let mut path = self.root_path.clone();
        for seg in segments.into_iter().rev() {
            path.push(seg);
        }
        path
    }

    /// Devuelve los IDs de los hijos directos de `dir_id` en su orden actual.
    #[allow(dead_code)]
    pub fn children(&self, dir_id: u32) -> Vec<u32> {
        let mut out = Vec::new();
        let Some(dir) = self.nodes.get(dir_id as usize) else {
            return out;
        };
        let mut cur = dir.first_child;
        while cur != NONE_NODE {
            out.push(cur);
            cur = self.nodes[cur as usize].next_sibling;
        }
        out
    }

    fn to_child_node(&self, id: u32) -> ChildNode {
        let node = &self.nodes[id as usize];
        ChildNode {
            id,
            parent_id: node.parent,
            name: self.node_name(id).to_string(),
            is_dir: node.is_dir(),
            has_children: node.first_child != NONE_NODE,
            size: node.size,
            files: node.files,
            modified: node.modified,
            category: node.category,
            safety: node.safety,
        }
    }

    /// Devuelve una página de hijos directos de `parent_id`, con orden y paginación.
    ///
    /// Si el orden es el predeterminado (`Size` + `Desc`), recorre la lista enlazada
    /// directamente sin reordenar (óptimo para carpetas con decenas de miles de hijos).
    pub fn get_children_page(
        &self,
        parent_id: u32,
        offset: u32,
        limit: u32,
        sort_by: SortBy,
        sort_dir: SortDir,
    ) -> Option<ChildrenPage> {
        let parent = self.nodes.get(parent_id as usize)?;
        let parent_size = parent.size;
        let capped_limit = limit.clamp(1, 500) as usize;
        let start = offset as usize;

        if sort_by == SortBy::Size && sort_dir == SortDir::Desc {
            let mut total: u32 = 0;
            let mut items: Vec<ChildNode> = Vec::with_capacity(capped_limit.min(64));
            let mut cur = parent.first_child;

            while cur != NONE_NODE {
                let node = &self.nodes[cur as usize];
                if !node.deleted {
                    let idx = total as usize;
                    if idx >= start && items.len() < capped_limit {
                        items.push(self.to_child_node(cur));
                    }
                    total = total.saturating_add(1);
                }
                cur = node.next_sibling;
            }

            return Some(ChildrenPage {
                parent_id,
                parent_size,
                total_count: total,
                items,
            });
        }

        let mut ids: Vec<u32> = Vec::new();
        let mut cur = parent.first_child;
        while cur != NONE_NODE {
            let node = &self.nodes[cur as usize];
            if !node.deleted {
                ids.push(cur);
            }
            cur = node.next_sibling;
        }

        ids.sort_unstable_by(|&a, &b| {
            let na = &self.nodes[a as usize];
            let nb = &self.nodes[b as usize];
            let ord = match sort_by {
                SortBy::Size => na.size.cmp(&nb.size),
                SortBy::Name => self
                    .interner
                    .resolve(&na.name)
                    .to_lowercase()
                    .cmp(&self.interner.resolve(&nb.name).to_lowercase()),
                SortBy::Modified => na.modified.cmp(&nb.modified),
            };
            match sort_dir {
                SortDir::Asc => ord,
                SortDir::Desc => ord.reverse(),
            }
        });

        let total_count = ids.len() as u32;
        let items = ids
            .into_iter()
            .skip(start)
            .take(capped_limit)
            .map(|id| self.to_child_node(id))
            .collect();

        Some(ChildrenPage {
            parent_id,
            parent_size,
            total_count,
            items,
        })
    }

    /// Devuelve el camino desde la raíz hasta `node_id` para la barra de ruta clicable.
    pub fn get_breadcrumbs(&self, node_id: u32) -> Vec<BreadcrumbItem> {
        if self.nodes.get(node_id as usize).is_none() {
            return Vec::new();
        }

        let mut chain = Vec::new();
        let mut cur = node_id;
        while cur != NONE_NODE {
            let name = if cur == 0 {
                self.root_path.to_string_lossy().into_owned()
            } else {
                self.node_name(cur).to_string()
            };
            chain.push(BreadcrumbItem { id: cur, name });
            cur = self.nodes[cur as usize].parent;
        }
        chain.reverse();
        chain
    }

    /// Busca nodos en el índice aplicando filtros de texto, extensión, tamaño mínimo y antigüedad.
    /// Devuelve los resultados ordenados de mayor a menor tamaño (hasta `limit`).
    pub fn search(&self, query: &SearchQuery, now_secs: u64) -> SearchResponse {
        let started = std::time::Instant::now();
        let needle = query.text.trim().to_lowercase();
        let extensions: Vec<String> = query
            .extension
            .as_deref()
            .unwrap_or("")
            .split([',', ';', ' '])
            .map(|s| s.trim().trim_start_matches('.').to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        let cutoff_secs = if query.older_than_days > 0 {
            Some(now_secs.saturating_sub(u64::from(query.older_than_days) * 86_400))
        } else {
            None
        };

        let capped_limit = query.limit.clamp(1, 500) as usize;
        let has_ext_filter = !extensions.is_empty();
        let has_text_filter = !needle.is_empty();

        // Filtrar primero por enteros baratos antes de resolver cadenas en el interner.
        let mut matched_ids: Vec<(u32, u64)> = Vec::new();
        for (idx, node) in self.nodes.iter().enumerate().skip(1) {
            if node.deleted {
                continue;
            }
            if node.size < query.min_bytes {
                continue;
            }
            if (query.files_only || has_ext_filter) && node.is_dir() {
                continue;
            }
            if let Some(cutoff) = cutoff_secs
                && (node.modified == 0 || node.modified > cutoff)
            {
                continue;
            }

            if has_ext_filter || has_text_filter {
                let name_lower = self.interner.resolve(&node.name).to_lowercase();
                if has_ext_filter {
                    let matches_ext = name_lower
                        .rfind('.')
                        .map(|dot| &name_lower[dot + 1..])
                        .is_some_and(|ext| extensions.iter().any(|wanted| wanted == ext));
                    if !matches_ext {
                        continue;
                    }
                }
                if has_text_filter && !name_lower.contains(&needle) {
                    continue;
                }
            }

            matched_ids.push((idx as u32, node.size));
        }

        let total_matches = matched_ids.len() as u32;

        // Ordenar solo lo necesario: si hay muchos resultados, ordenar por tamaño descendente.
        if matched_ids.len() > capped_limit {
            matched_ids.select_nth_unstable_by(capped_limit, |a, b| b.1.cmp(&a.1));
            matched_ids.truncate(capped_limit);
        }
        matched_ids.sort_unstable_by_key(|a| std::cmp::Reverse(a.1));

        let items = matched_ids
            .into_iter()
            .map(|(id, _)| {
                let node = &self.nodes[id as usize];
                SearchResultItem {
                    id,
                    parent_id: node.parent,
                    name: self.node_name(id).to_string(),
                    path: self.node_path(id).to_string_lossy().into_owned(),
                    is_dir: node.is_dir(),
                    size: node.size,
                    files: node.files,
                    modified: node.modified,
                    category: node.category,
                    safety: node.safety,
                }
            })
            .collect();

        SearchResponse {
            total_matches,
            duration_ms: started.elapsed().as_millis() as u64,
            items,
        }
    }

    /// Marca `node_id` y todos sus descendientes como borrados y resta su tamaño y conteo
    /// de archivos en todos sus ancestros, sin necesidad de reescanear el disco.
    pub fn mark_deleted(&mut self, node_id: u32) -> u64 {
        if node_id == 0 {
            return 0;
        }
        let Some(target) = self.nodes.get(node_id as usize) else {
            return 0;
        };
        if target.deleted {
            return 0;
        }

        let freed_bytes = target.size;
        let freed_files = target.files;
        let parent_start = target.parent;

        // Marcar el subárbol como borrado de forma iterativa y contar carpetas eliminadas.
        let mut stack = vec![node_id];
        let mut removed_dirs: u32 = 0;
        while let Some(cur) = stack.pop() {
            if self.nodes[cur as usize].deleted {
                continue;
            }
            self.nodes[cur as usize].deleted = true;
            if self.nodes[cur as usize].is_dir() {
                removed_dirs = removed_dirs.saturating_add(1);
                let mut child = self.nodes[cur as usize].first_child;
                while child != NONE_NODE {
                    stack.push(child);
                    child = self.nodes[child as usize].next_sibling;
                }
            }
        }

        self.total_files = self.total_files.saturating_sub(freed_files);
        self.total_dirs = self.total_dirs.saturating_sub(removed_dirs);

        // Restar tamaño y archivos a lo largo de la cadena de ancestros y mantener orden.
        let mut cur_parent = parent_start;
        let mut scratch: Vec<u32> = Vec::new();
        while cur_parent != NONE_NODE {
            let p = &mut self.nodes[cur_parent as usize];
            p.size = p.size.saturating_sub(freed_bytes);
            p.files = p.files.saturating_sub(freed_files);

            // Reordenar hijos activos del ancestro para que árbol y mapa sigan ordenados.
            let first = p.first_child;
            if first != NONE_NODE && self.nodes[first as usize].next_sibling != NONE_NODE {
                scratch.clear();
                let mut c = first;
                while c != NONE_NODE {
                    scratch.push(c);
                    c = self.nodes[c as usize].next_sibling;
                }
                scratch.sort_unstable_by(|&a, &b| {
                    let na = &self.nodes[a as usize];
                    let nb = &self.nodes[b as usize];
                    na.deleted
                        .cmp(&nb.deleted)
                        .then_with(|| nb.size.cmp(&na.size))
                });
                self.nodes[cur_parent as usize].first_child = scratch[0];
                for pair in scratch.windows(2) {
                    self.nodes[pair[0] as usize].next_sibling = pair[1];
                }
                if let Some(&last) = scratch.last() {
                    self.nodes[last as usize].next_sibling = NONE_NODE;
                }
            }

            cur_parent = self.nodes[cur_parent as usize].parent;
        }

        freed_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_struct_stays_compact() {
        assert_eq!(std::mem::size_of::<Node>(), 40);
    }

    #[test]
    fn finalize_sums_bottom_up_and_sorts_children_descending() {
        let mut index = ScanIndex::new(PathBuf::from("C:\\TestRoot"));
        let docs = index.add_node(0, "Docs", NodeKind::Dir, 0, 100);
        let videos = index.add_node(0, "Videos", NodeKind::Dir, 0, 200);
        let readme = index.add_node(0, "readme.txt", NodeKind::File, 50, 150);

        let _doc_a = index.add_node(docs, "a.pdf", NodeKind::File, 300, 110);
        let _doc_b = index.add_node(docs, "b.pdf", NodeKind::File, 700, 120);
        let clip = index.add_node(videos, "clip.mp4", NodeKind::File, 5_000, 300);

        index.finalize();

        assert_eq!(index.root_size(), 6_050);
        assert_eq!(index.nodes[0].files, 4);
        assert_eq!(index.nodes[0].modified, 300);
        assert_eq!(index.nodes[docs as usize].size, 1_000);
        assert_eq!(index.nodes[docs as usize].files, 2);
        assert_eq!(index.nodes[videos as usize].size, 5_000);

        // Hijos de la raíz ordenados: Videos (5000) > Docs (1000) > readme.txt (50)
        assert_eq!(index.children(0), vec![videos, docs, readme]);

        // Hijos de Docs ordenados: b.pdf (700) > a.pdf (300)
        let docs_children: Vec<&str> = index
            .children(docs)
            .into_iter()
            .map(|id| index.node_name(id))
            .collect();
        assert_eq!(docs_children, vec!["b.pdf", "a.pdf"]);

        // Reconstrucción de ruta
        assert_eq!(
            index.node_path(clip),
            PathBuf::from("C:\\TestRoot").join("Videos").join("clip.mp4")
        );
    }

    #[test]
    fn interner_deduplicates_repeated_names() {
        let mut index = ScanIndex::new(PathBuf::from("C:\\Root"));
        let a = index.add_node(0, "proj_a", NodeKind::Dir, 0, 0);
        let b = index.add_node(0, "proj_b", NodeKind::Dir, 0, 0);
        let nm_a = index.add_node(a, "node_modules", NodeKind::Dir, 0, 0);
        let nm_b = index.add_node(b, "node_modules", NodeKind::Dir, 0, 0);

        assert_eq!(index.nodes[nm_a as usize].name, index.nodes[nm_b as usize].name);
        assert_eq!(index.node_name(nm_a), "node_modules");
    }

    #[test]
    fn get_children_page_paginates_and_sorts() {
        let mut index = ScanIndex::new(PathBuf::from("C:\\Root"));
        let _c = index.add_node(0, "charlie.txt", NodeKind::File, 100, 300);
        let _a = index.add_node(0, "alpha.txt", NodeKind::File, 500, 100);
        let _b = index.add_node(0, "beta.txt", NodeKind::File, 300, 200);
        index.finalize();

        // Predeterminado: Size Desc con paginación
        let page1 = index
            .get_children_page(0, 0, 2, SortBy::Size, SortDir::Desc)
            .expect("page1");
        assert_eq!(page1.total_count, 3);
        assert_eq!(page1.parent_size, 900);
        assert_eq!(
            page1.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(),
            vec!["alpha.txt", "beta.txt"]
        );

        let page2 = index
            .get_children_page(0, 2, 2, SortBy::Size, SortDir::Desc)
            .expect("page2");
        assert_eq!(
            page2.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(),
            vec!["charlie.txt"]
        );

        // Orden por nombre ascendente
        let by_name = index
            .get_children_page(0, 0, 10, SortBy::Name, SortDir::Asc)
            .expect("by_name");
        assert_eq!(
            by_name.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(),
            vec!["alpha.txt", "beta.txt", "charlie.txt"]
        );

        // Orden por fecha descendente
        let by_mod = index
            .get_children_page(0, 0, 10, SortBy::Modified, SortDir::Desc)
            .expect("by_mod");
        assert_eq!(
            by_mod.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(),
            vec!["charlie.txt", "beta.txt", "alpha.txt"]
        );
    }

    #[test]
    fn get_breadcrumbs_builds_chain_from_root() {
        let mut index = ScanIndex::new(PathBuf::from("C:\\"));
        let users = index.add_node(0, "Users", NodeKind::Dir, 0, 0);
        let raul = index.add_node(users, "Raul", NodeKind::Dir, 0, 0);
        index.finalize();

        let crumbs = index.get_breadcrumbs(raul);
        assert_eq!(
            crumbs.iter().map(|c| (c.id, c.name.as_str())).collect::<Vec<_>>(),
            vec![(0, "C:\\"), (users, "Users"), (raul, "Raul")]
        );
    }

    #[test]
    fn search_filters_by_text_extension_size_and_age() {
        let mut index = ScanIndex::new(PathBuf::from("C:\\Root"));
        let now: u64 = 1_800_000_000;
        let old_ts = now - (120 * 86_400); // hace 120 días
        let recent_ts = now - (5 * 86_400); // hace 5 días

        let vids = index.add_node(0, "Videos", NodeKind::Dir, 0, recent_ts);
        let _big_mp4 = index.add_node(vids, "pelicula_4k.mp4", NodeKind::File, 2_000_000_000, old_ts);
        let _small_mp4 = index.add_node(vids, "clip.mp4", NodeKind::File, 50_000_000, recent_ts);
        let _big_mkv = index.add_node(vids, "serie.mkv", NodeKind::File, 1_500_000_000, recent_ts);
        let _doc = index.add_node(0, "manual.pdf", NodeKind::File, 5_000_000, old_ts);
        index.finalize();

        // Vídeos > 1 GB (mp4, mkv) ordenados de mayor a menor
        let res = index.search(
            &SearchQuery {
                text: String::new(),
                extension: Some("mp4, mkv".to_string()),
                min_bytes: 1_000_000_000,
                older_than_days: 0,
                files_only: true,
                limit: 50,
            },
            now,
        );
        assert_eq!(res.total_matches, 2);
        assert_eq!(
            res.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(),
            vec!["pelicula_4k.mp4", "serie.mkv"]
        );

        // Sin modificar hace más de 90 días + texto "pelicula"
        let old_res = index.search(
            &SearchQuery {
                text: "PELICULA".to_string(),
                extension: None,
                min_bytes: 0,
                older_than_days: 90,
                files_only: true,
                limit: 50,
            },
            now,
        );
        assert_eq!(old_res.total_matches, 1);
        assert_eq!(old_res.items[0].name, "pelicula_4k.mp4");
    }
}
