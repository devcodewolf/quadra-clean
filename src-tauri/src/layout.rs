use serde::Serialize;
use specta::Type;

use crate::index::{ScanIndex, NONE_NODE};

/// Rectángulo listo para dibujar en el canvas 2D del treemap.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TreemapRect {
    pub id: u32,
    pub parent_id: u32,
    pub name: String,
    #[specta(type = specta_typescript::Number)]
    pub size: u64,
    pub files: u32,
    #[specta(type = specta_typescript::Number)]
    pub modified: u64,
    pub is_dir: bool,
    /// `true` cuando el bloque actúa como contenedor padre con hijos visibles dentro.
    pub is_container: bool,
    /// `true` cuando agrupa varios elementos demasiado pequeños para mostrarse solos.
    pub is_other: bool,
    pub depth: u8,
    pub category: u8,
    pub safety: u8,
    #[specta(type = specta_typescript::Number)]
    pub x: f32,
    #[specta(type = specta_typescript::Number)]
    pub y: f32,
    #[specta(type = specta_typescript::Number)]
    pub w: f32,
    #[specta(type = specta_typescript::Number)]
    pub h: f32,
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Debug, Clone, Copy)]
struct WeightedItem<T> {
    data: T,
    area: f64,
}

fn worst_aspect(row_areas: &[f64], side: f64) -> f64 {
    if row_areas.is_empty() || side <= 0.0 {
        return f64::INFINITY;
    }
    let sum: f64 = row_areas.iter().sum();
    if sum <= 0.0 {
        return f64::INFINITY;
    }
    let max_a = row_areas.iter().copied().fold(0.0_f64, f64::max);
    let min_a = row_areas.iter().copied().fold(f64::INFINITY, f64::min);
    if min_a <= 0.0 {
        return f64::INFINITY;
    }
    let s2 = sum * sum;
    let w2 = side * side;
    ((w2 * max_a) / s2).max(s2 / (w2 * min_a))
}

/// Calcula rectángulos mediante el algoritmo *squarified treemap* (Bruls et al.).
/// Los pesos deben venir ordenados de mayor a menor y ser positivos.
fn squarify<T: Copy>(items: &[(T, f64)], bounds: Rect) -> Vec<(T, Rect)> {
    if items.is_empty() || bounds.w <= 0.0 || bounds.h <= 0.0 {
        return Vec::new();
    }

    let total_weight: f64 = items.iter().map(|(_, w)| *w).filter(|w| *w > 0.0).sum();
    if total_weight <= 0.0 {
        return Vec::new();
    }

    let total_area = bounds.w * bounds.h;
    let scale = total_area / total_weight;

    let scaled: Vec<WeightedItem<T>> = items
        .iter()
        .filter(|(_, w)| *w > 0.0)
        .map(|(data, w)| WeightedItem {
            data: *data,
            area: *w * scale,
        })
        .collect();

    let mut result: Vec<(T, Rect)> = Vec::with_capacity(scaled.len());
    let mut rem = bounds;
    let mut idx = 0;

    while idx < scaled.len() && rem.w > 0.0 && rem.h > 0.0 {
        let short_side = rem.w.min(rem.h);
        let mut row: Vec<WeightedItem<T>> = Vec::new();
        let mut row_areas: Vec<f64> = Vec::new();

        while idx < scaled.len() {
            let candidate = scaled[idx];
            if row.is_empty() {
                row.push(candidate);
                row_areas.push(candidate.area);
                idx += 1;
                continue;
            }

            let current_worst = worst_aspect(&row_areas, short_side);
            row_areas.push(candidate.area);
            let next_worst = worst_aspect(&row_areas, short_side);

            if next_worst <= current_worst {
                row.push(candidate);
                idx += 1;
            } else {
                row_areas.pop();
                break;
            }
        }

        let row_sum: f64 = row_areas.iter().sum();
        if row_sum <= 0.0 {
            break;
        }

        if rem.w >= rem.h {
            // Columna vertical a la izquierda
            let col_w = (row_sum / rem.h).min(rem.w);
            let mut cy = rem.y;
            let max_y = rem.y + rem.h;

            for (i, item) in row.iter().enumerate() {
                let item_h = if i + 1 == row.len() {
                    (max_y - cy).max(0.0)
                } else {
                    (item.area / col_w).min((max_y - cy).max(0.0))
                };
                result.push((
                    item.data,
                    Rect {
                        x: rem.x,
                        y: cy,
                        w: col_w,
                        h: item_h,
                    },
                ));
                cy += item_h;
            }

            rem.x += col_w;
            rem.w = (rem.w - col_w).max(0.0);
        } else {
            // Fila horizontal arriba
            let row_h = (row_sum / rem.w).min(rem.h);
            let mut cx = rem.x;
            let max_x = rem.x + rem.w;

            for (i, item) in row.iter().enumerate() {
                let item_w = if i + 1 == row.len() {
                    (max_x - cx).max(0.0)
                } else {
                    (item.area / row_h).min((max_x - cx).max(0.0))
                };
                result.push((
                    item.data,
                    Rect {
                        x: cx,
                        y: rem.y,
                        w: item_w,
                        h: row_h,
                    },
                ));
                cx += item_w;
            }

            rem.y += row_h;
            rem.h = (rem.h - row_h).max(0.0);
        }
    }

    result
}

#[derive(Debug, Clone, Copy)]
enum EntryRef {
    Node(u32),
    Other { count: u32, files: u32, size: u64 },
}

const HEADER_HEIGHT: f64 = 22.0;
const CONTAINER_PAD: f64 = 4.0;
const MIN_CONTAINER_W: f64 = 96.0;
const MIN_CONTAINER_H: f64 = 64.0;

/// Genera la lista de rectángulos visibles para `root_id` dentro de `width × height`.
///
/// - Respeta `max_depth` (limitado a 3 niveles para mantener legibilidad).
/// - Agrupa en un bloque `"Otros"` los elementos cuya área estimada quede por debajo de `min_px²`.
pub fn build_treemap(
    index: &ScanIndex,
    root_id: u32,
    width: f32,
    height: f32,
    max_depth: u8,
    min_px: f32,
) -> Option<Vec<TreemapRect>> {
    index.nodes.get(root_id as usize)?;

    let w = f64::from(width);
    let h = f64::from(height);
    if w < 10.0 || h < 10.0 {
        return Some(Vec::new());
    }

    let capped_depth = max_depth.clamp(1, 3);
    let min_side = f64::from(min_px.max(8.0));
    let min_area = min_side * min_side;

    let mut out: Vec<TreemapRect> = Vec::with_capacity(128);
    layout_children(
        index,
        root_id,
        Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
        },
        1,
        capped_depth,
        min_area,
        &mut out,
    );

    Some(out)
}

fn layout_children(
    index: &ScanIndex,
    parent_id: u32,
    bounds: Rect,
    depth: u8,
    max_depth: u8,
    min_area: f64,
    out: &mut Vec<TreemapRect>,
) {
    let parent = &index.nodes[parent_id as usize];
    if parent.first_child == NONE_NODE || bounds.w < 8.0 || bounds.h < 8.0 {
        return;
    }

    // Recoger hijos no borrados con tamaño > 0 (ya vienen ordenados de mayor a menor).
    let mut visible: Vec<(u32, u64)> = Vec::new();
    let mut total_size: u64 = 0;
    let mut cur = parent.first_child;
    while cur != NONE_NODE {
        let node = &index.nodes[cur as usize];
        if !node.deleted && node.size > 0 {
            visible.push((cur, node.size));
            total_size = total_size.saturating_add(node.size);
        }
        cur = node.next_sibling;
    }

    if visible.is_empty() || total_size == 0 {
        return;
    }

    let total_area = bounds.w * bounds.h;
    let area_per_byte = total_area / (total_size as f64);

    // Separar los elementos suficientemente grandes y agrupar la cola diminuta en "Otros".
    let mut entries: Vec<(EntryRef, f64)> = Vec::new();
    let mut other_size: u64 = 0;
    let mut other_count: u32 = 0;
    let mut other_files: u32 = 0;

    for (node_id, size) in visible {
        let est_area = (size as f64) * area_per_byte;
        if est_area >= min_area && entries.len() < 120 {
            entries.push((EntryRef::Node(node_id), size as f64));
        } else {
            other_size = other_size.saturating_add(size);
            other_count = other_count.saturating_add(1);
            other_files = other_files.saturating_add(index.nodes[node_id as usize].files);
        }
    }

    if other_size > 0 {
        if other_count == 1 && entries.is_empty() {
            // Si solo había 1 elemento pequeño en toda la carpeta, muéstralo tal cual.
            if let Some(first_id) = index.children(parent_id).into_iter().find(|&id| {
                let n = &index.nodes[id as usize];
                !n.deleted && n.size > 0
            }) {
                entries.push((EntryRef::Node(first_id), index.nodes[first_id as usize].size as f64));
            }
        } else {
            entries.push((
                EntryRef::Other {
                    count: other_count,
                    files: other_files,
                    size: other_size,
                },
                other_size as f64,
            ));
        }
    }

    // Asegurar orden descendente antes de squarify (por si "Otros" supera a los últimos elementos).
    entries.sort_by(|a, b| b.1.total_cmp(&a.1));

    let rects = squarify(&entries, bounds);

    for (entry, r) in rects {
        if r.w < 2.0 || r.h < 2.0 {
            continue;
        }

        match entry {
            EntryRef::Other { count, files, size } => {
                out.push(TreemapRect {
                    id: NONE_NODE,
                    parent_id,
                    name: format!("Otros ({count})"),
                    size,
                    files,
                    modified: 0,
                    is_dir: false,
                    is_container: false,
                    is_other: true,
                    depth,
                    category: 10, // Otros
                    safety: 1,    // Con cuidado
                    x: r.x as f32,
                    y: r.y as f32,
                    w: r.w as f32,
                    h: r.h as f32,
                });
            }
            EntryRef::Node(node_id) => {
                let node = &index.nodes[node_id as usize];
                let can_nest = node.is_dir()
                    && node.first_child != NONE_NODE
                    && depth < max_depth
                    && r.w >= MIN_CONTAINER_W
                    && r.h >= MIN_CONTAINER_H;

                out.push(TreemapRect {
                    id: node_id,
                    parent_id,
                    name: index.node_name(node_id).to_string(),
                    size: node.size,
                    files: node.files,
                    modified: node.modified,
                    is_dir: node.is_dir(),
                    is_container: can_nest,
                    is_other: false,
                    depth,
                    category: node.category,
                    safety: node.safety,
                    x: r.x as f32,
                    y: r.y as f32,
                    w: r.w as f32,
                    h: r.h as f32,
                });

                if can_nest {
                    let inner = Rect {
                        x: r.x + CONTAINER_PAD,
                        y: r.y + HEADER_HEIGHT,
                        w: (r.w - CONTAINER_PAD * 2.0).max(0.0),
                        h: (r.h - HEADER_HEIGHT - CONTAINER_PAD).max(0.0),
                    };
                    layout_children(index, node_id, inner, depth + 1, max_depth, min_area, out);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::index::NodeKind;

    #[test]
    fn squarify_fills_bounds_without_overlap() {
        let items = vec![(1u32, 60.0), (2, 25.0), (3, 10.0), (4, 5.0)];
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            w: 1000.0,
            h: 500.0,
        };
        let rects = squarify(&items, bounds);
        assert_eq!(rects.len(), 4);

        let total_area: f64 = rects.iter().map(|(_, r)| r.w * r.h).sum();
        assert!((total_area - 500_000.0).abs() < 1.0);

        for (_, r) in &rects {
            assert!(r.x >= -0.01 && r.y >= -0.01);
            assert!(r.x + r.w <= bounds.w + 0.01);
            assert!(r.y + r.h <= bounds.h + 0.01);
            assert!(r.w > 0.0 && r.h > 0.0);
        }

        // Comprobar que ningún par de rectángulos se solapa.
        for i in 0..rects.len() {
            for j in (i + 1)..rects.len() {
                let a = rects[i].1;
                let b = rects[j].1;
                let overlap_x = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
                let overlap_y = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
                assert!(
                    overlap_x <= 0.01 || overlap_y <= 0.01,
                    "Solapamiento detectado entre {i} y {j}"
                );
            }
        }
    }

    #[test]
    fn build_treemap_nests_directories_and_groups_tiny_items() {
        let mut index = ScanIndex::new(PathBuf::from("C:\\Root"));
        let games = index.add_node(0, "Games", NodeKind::Dir, 0, 0);
        let _big_game = index.add_node(games, "Cyberpunk", NodeKind::File, 50_000, 0);
        let _small_game = index.add_node(games, "Hades", NodeKind::File, 20_000, 0);
        let _videos = index.add_node(0, "Videos", NodeKind::File, 30_000, 0);

        // Añadir 15 archivos diminutos que deben agruparse en "Otros"
        for i in 0..15 {
            index.add_node(0, &format!("tiny_{i}.txt"), NodeKind::File, 10, 0);
        }

        index.finalize();

        let rects = build_treemap(&index, 0, 1000.0, 600.0, 2, 24.0).expect("treemap");
        assert!(rects.iter().any(|r| r.name == "Games" && r.is_container));
        assert!(rects.iter().any(|r| r.name == "Cyberpunk" && r.depth == 2));
        assert!(rects.iter().any(|r| r.is_other && r.name.starts_with("Otros")));
    }
}
