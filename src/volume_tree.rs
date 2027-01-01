use super::backend::DiskRow;
use std::{io::BufReader, path::Path};

pub struct VolumeTree {
    nodes: Vec<Node>,
    pub files: u64,
    pub directories: u64,
}

struct Node {
    row: DiskRow,
    children: Vec<usize>,
}

impl VolumeTree {
    pub fn read(reader: impl std::io::Read) -> Result<Self, serde_json::Error> {
        use serde::de::Deserializer;
        let mut deserializer = serde_json::Deserializer::from_reader(BufReader::new(reader));
        let tree = deserializer.deserialize_seq(TreeVisitor)?;
        deserializer.end()?;
        Ok(tree)
    }

    fn empty() -> Self {
        Self {
            nodes: Vec::new(),
            files: 0,
            directories: 0,
        }
    }

    #[cfg(test)]
    fn from_rows(rows: Vec<DiskRow>) -> Self {
        let mut tree = Self::empty();
        let mut ancestry = Vec::new();
        for row in rows {
            tree.insert(row, &mut ancestry);
        }
        tree
    }

    fn insert(&mut self, row: DiskRow, ancestry: &mut Vec<usize>) {
        let index = self.nodes.len();
        let parent_path = row.path.rsplit_once('\\').map(|(parent, _)| parent);
        while let Some(&parent) = ancestry.last() {
            if parent_path == Some(self.nodes[parent].row.path.trim_end_matches('\\')) {
                break;
            }
            ancestry.pop();
        }
        if index != 0 {
            self.nodes[ancestry.last().copied().unwrap_or(0)]
                .children
                .push(index);
        }
        if row.is_dir {
            self.directories += u64::from(index != 0);
            ancestry.push(index);
        } else {
            self.files += 1;
        }
        self.nodes.push(Node {
            row,
            children: Vec::new(),
        });
    }

    pub fn root(&self) -> Option<usize> {
        (!self.nodes.is_empty()).then_some(0)
    }

    pub fn row(&self, index: usize) -> &DiskRow {
        &self.nodes[index].row
    }

    pub fn find(&self, path: &str) -> Option<usize> {
        self.nodes
            .iter()
            .position(|node| Path::new(&node.row.path) == Path::new(path))
    }

    pub fn rows_in(&self, index: usize) -> Vec<DiskRow> {
        self.nodes[index]
            .children
            .iter()
            .map(|&child| self.row(child).clone())
            .collect()
    }

    pub fn map(&self, scope: usize, aspect: f32) -> Vec<Tile> {
        let mut tiles = Vec::new();
        self.partition(
            &self.nodes[scope].children,
            Rect {
                x: 0.,
                y: 0.,
                width: 1.,
                height: 1.,
            },
            aspect,
            0,
            &mut tiles,
        );
        tiles
    }

    fn partition(
        &self,
        entries: &[usize],
        rect: Rect,
        aspect: f32,
        depth: usize,
        tiles: &mut Vec<Tile>,
    ) {
        if entries.is_empty() {
            return;
        }
        let total: u64 = entries.iter().map(|&index| self.row(index).size).sum();
        if total == 0 {
            return;
        }
        if entries.len() == 1 {
            let index = entries[0];
            let children = &self.nodes[index].children;
            let child_bytes: u64 = children.iter().map(|&child| self.row(child).size).sum();
            if !children.is_empty() && child_bytes > 0 && rect.area() > 0.018 && depth < 16 {
                let fraction = (child_bytes as f64 / total as f64).min(1.) as f32;
                if fraction < 1. {
                    let (contents, own) = rect.split(fraction, aspect);
                    self.partition(children, contents, aspect, depth + 1, tiles);
                    tiles.push(Tile {
                        rect: own,
                        bytes: total - child_bytes,
                        entry: Some(index),
                        count: 1,
                    });
                } else {
                    self.partition(children, rect, aspect, depth + 1, tiles);
                }
            } else {
                tiles.push(Tile {
                    rect,
                    bytes: total,
                    entry: Some(index),
                    count: 1,
                });
            }
            return;
        }
        if rect.area() < 0.0025 || depth >= 24 {
            tiles.push(Tile {
                rect,
                bytes: total,
                entry: None,
                count: entries.len(),
            });
            return;
        }
        let mut split = 1;
        let mut before = self.row(entries[0]).size;
        while split + 1 < entries.len()
            && before as f64 + (self.row(entries[split]).size as f64 / 2.) < total as f64 / 2.
        {
            before += self.row(entries[split]).size;
            split += 1;
        }
        if before == 0 || before == total {
            let pivot = entries
                .iter()
                .rposition(|&index| self.row(index).size > 0)
                .unwrap();
            let start = entries
                .iter()
                .position(|&index| self.row(index).size > 0)
                .unwrap();
            if start == 0 && pivot == entries.len() - 1 {
                tiles.push(Tile {
                    rect,
                    bytes: total,
                    entry: None,
                    count: entries.len(),
                });
            } else {
                self.partition(&entries[start..=pivot], rect, aspect, depth + 1, tiles);
            }
            return;
        }
        let (left, right) = rect.split((before as f64 / total as f64) as f32, aspect);
        self.partition(&entries[..split], left, aspect, depth + 1, tiles);
        self.partition(&entries[split..], right, aspect, depth + 1, tiles);
    }
}

struct TreeVisitor;

impl<'de> serde::de::Visitor<'de> for TreeVisitor {
    type Value = VolumeTree;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a list of NTFS tree entries")
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut rows: A) -> Result<VolumeTree, A::Error> {
        let mut tree = VolumeTree::empty();
        let mut ancestry = Vec::new();
        while let Some(row) = rows.next_element()? {
            tree.insert(row, &mut ancestry);
        }
        Ok(tree)
    }
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn area(self) -> f32 {
        self.width * self.height
    }

    fn split(self, fraction: f32, aspect: f32) -> (Self, Self) {
        if self.width * aspect >= self.height {
            let width = self.width * fraction;
            (
                Self { width, ..self },
                Self {
                    x: self.x + width,
                    width: self.width - width,
                    ..self
                },
            )
        } else {
            let height = self.height * fraction;
            (
                Self { height, ..self },
                Self {
                    y: self.y + height,
                    height: self.height - height,
                    ..self
                },
            )
        }
    }
}

pub struct Tile {
    pub rect: Rect,
    pub bytes: u64,
    pub entry: Option<usize>,
    pub count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_includes_nested_files_and_all_small_entries() {
        let row = |path: String, size, is_dir| DiskRow { path, size, is_dir };
        let mut rows = vec![
            row(r"C:\".into(), 1_000, true),
            row(r"C:\Folder".into(), 700, true),
            row(r"C:\Folder\large.bin".into(), 700, false),
        ];
        rows.extend((0..300).map(|index| row(format!(r"C:\small-{index}.dat"), 1, false)));
        let tree = VolumeTree::from_rows(rows);
        let map = tree.map(0, 1.7);
        assert!(map.iter().any(|tile| tile.entry == Some(2)));
        assert!(map.iter().any(|tile| tile.entry.is_none()));
        assert_eq!(map.iter().map(|tile| tile.bytes).sum::<u64>(), 1_000);
        assert!((map.iter().map(|tile| tile.rect.area()).sum::<f32>() - 1.).abs() < 0.001);
        assert_eq!(tree.rows_in(tree.find(r"C:\Folder").unwrap()).len(), 1);
    }
}
