use std::path::PathBuf;

use lasso::{Rodeo, Spur};

/// Centinela para indicar ausencia de nodo (padre de raíz, sin hijos o fin de hermanos).
pub const NONE_NODE: u32 = u32::MAX;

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
}
