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
    parent: usize,
    files: usize,
    folders: usize,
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
        tree.count_descendants();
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
        let parent = ancestry.last().copied().unwrap_or(0);
        if index != 0 {
            self.nodes[parent].children.push(index);
        }
        if row.is_dir {
            self.directories += u64::from(index != 0);
            ancestry.push(index);
        } else {
            self.files += 1;
        }
        self.nodes.push(Node {
            children: Vec::new(),
            parent,
            files: usize::from(!row.is_dir),
            folders: 0,
            row,
        });
    }

    fn count_descendants(&mut self) {
        for index in (0..self.nodes.len()).rev() {
            let node = &self.nodes[index];
            let mut files = node.files;
            let mut folders = 0;
            for &child in &node.children {
                let child = &self.nodes[child];
                files += child.files;
                folders += child.folders + usize::from(child.row.is_dir);
            }
            self.nodes[index].files = files;
            self.nodes[index].folders = folders;
        }
    }

    pub fn counts_in(&self, index: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.nodes[index].children.iter().map(|&child| {
            let node = &self.nodes[child];
            (node.files, node.folders)
        })
    }

    pub fn root(&self) -> Option<usize> {
        (!self.nodes.is_empty()).then_some(0)
    }

    pub fn row(&self, index: usize) -> &DiskRow {
        &self.nodes[index].row
    }

    pub fn find(&self, path: &str) -> Option<usize> {
        if let Some(root) = self.nodes.first()
            && root
                .row
                .path
                .trim_end_matches(['\\', '/'])
                .eq_ignore_ascii_case(path.trim_end_matches(['\\', '/']))
        {
            return Some(0);
        }
        self.nodes.iter().position(|node| {
            !node.row.path.is_empty() && Path::new(&node.row.path) == Path::new(path)
        })
    }

    pub fn rename_path(&mut self, path: &str, name: &str) {
        let Some(index) = self.find(path).filter(|&index| index != 0) else {
            return;
        };
        let old = self.nodes[index].row.path.clone();
        let new = Path::new(&old).with_file_name(name);
        let mut pending = vec![index];
        while let Some(index) = pending.pop() {
            let node = &mut self.nodes[index];
            if let Some(suffix) = node.row.path.strip_prefix(&old) {
                node.row.path = format!("{}{suffix}", new.display());
            }
            pending.extend(node.children.iter().copied());
        }
    }

    pub fn remove_path(&mut self, path: &str) {
        let Some(index) = self.find(path).filter(|&index| index != 0) else {
            return;
        };
        let node = &self.nodes[index];
        let (size, files, folders) = (
            node.row.size,
            node.files,
            node.folders + usize::from(node.row.is_dir),
        );
        let mut parent = node.parent;
        self.nodes[parent].children.retain(|&child| child != index);
        self.files -= files as u64;
        self.directories -= folders as u64;
        loop {
            let node = &mut self.nodes[parent];
            node.row.size = node.row.size.saturating_sub(size);
            node.files -= files;
            node.folders -= folders;
            if parent == 0 {
                break;
            }
            parent = node.parent;
        }

        let mut pending = vec![index];
        while let Some(index) = pending.pop() {
            let node = &mut self.nodes[index];
            pending.append(&mut node.children);
            node.row.path = String::new();
        }
    }

    pub fn rows_in(&self, index: usize) -> Vec<DiskRow> {
        self.nodes[index]
            .children
            .iter()
            .map(|&child| self.row(child).clone())
            .collect()
    }

    pub fn map(&self, scope: usize, aspect: f32) -> Vec<Tile> {
        self.layout(scope, aspect).0
    }

    pub fn layout(&self, scope: usize, aspect: f32) -> (Vec<Tile>, Vec<FolderRegion>) {
        // Keep subpixel groups bounded independently of directory depth.
        const MIN_AREA: f32 = 1. / 24_000.;
        let mut tiles = Vec::new();
        let mut regions = Vec::new();
        let mut pending = Vec::new();
        let root = Rect {
            x: 0.,
            y: 0.,
            width: 1.,
            height: 1.,
        };
        pending.push((&self.nodes[scope].children[..], root, scope));

        while let Some((entries, rect, parent)) = pending.pop() {
            let Some(first) = entries.iter().position(|&index| self.row(index).size > 0) else {
                continue;
            };
            let last = entries
                .iter()
                .rposition(|&index| self.row(index).size > 0)
                .unwrap();
            let entries = &entries[first..=last];
            let total: u64 = entries.iter().map(|&index| self.row(index).size).sum();

            if let &[index] = entries {
                let children = &self.nodes[index].children;
                let child_bytes: u64 = children.iter().map(|&child| self.row(child).size).sum();
                if child_bytes > 0 && rect.area() >= MIN_AREA {
                    if rect.area() >= 0.001 {
                        regions.push(FolderRegion {
                            rect,
                            entry: index,
                            parent,
                        });
                    }
                    if child_bytes < total {
                        let (contents, own) = rect.split(child_bytes as f64 / total as f64, aspect);
                        pending.push((children, contents, index));
                        tiles.push(Tile {
                            rect: own,
                            bytes: total - child_bytes,
                            entry: Some(index),
                            count: 1,
                            parent,
                        });
                    } else {
                        pending.push((children, rect, index));
                    }
                } else {
                    tiles.push(Tile {
                        rect,
                        bytes: total,
                        entry: Some(index),
                        count: 1,
                        parent,
                    });
                }
                continue;
            }

            if rect.area() < MIN_AREA {
                tiles.push(Tile {
                    rect,
                    bytes: total,
                    entry: None,
                    count: entries.len(),
                    parent,
                });
                continue;
            }

            let mut split = 1;
            let mut before = self.row(entries[0]).size;
            while split + 1 < entries.len()
                && before as u128 * 2 + (self.row(entries[split]).size as u128) < total as u128
            {
                before += self.row(entries[split]).size;
                split += 1;
            }
            let (left, right) = rect.split(before as f64 / total as f64, aspect);
            pending.push((&entries[split..], right, parent));
            pending.push((&entries[..split], left, parent));
        }
        (tiles, regions)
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
        tree.count_descendants();
        Ok(tree)
    }
}

#[derive(Clone, Copy, PartialEq, serde::Serialize)]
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

    fn split(self, fraction: f64, aspect: f32) -> (Self, Self) {
        if self.width * aspect >= self.height {
            let width = (self.width as f64 * fraction) as f32;
            (
                Self { width, ..self },
                Self {
                    x: self.x + width,
                    width: self.width - width,
                    ..self
                },
            )
        } else {
            let height = (self.height as f64 * fraction) as f32;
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

pub struct FolderRegion {
    pub rect: Rect,
    pub entry: usize,
    pub parent: usize,
}

pub struct Tile {
    pub rect: Rect,
    pub bytes: u64,
    pub entry: Option<usize>,
    pub count: usize,
    pub parent: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_includes_nested_files_and_all_small_entries() {
        let row = |path: String, size, is_dir| DiskRow { path, size, is_dir };
        let mut rows = vec![
            row("C:".into(), 1_000_000, true),
            row(r"C:\Folder".into(), 999_700, true),
            row(r"C:\Folder\large.bin".into(), 999_700, false),
        ];
        rows.extend((0..300).map(|index| row(format!(r"C:\small-{index}.dat"), 1, false)));
        let report = serde_json::to_vec(&rows).unwrap();
        let tree = VolumeTree::read(report.as_slice()).unwrap();
        assert_eq!(tree.counts_in(0).next(), Some((1, 0)));
        assert_eq!(tree.find(r"C:\"), Some(0));
        assert_eq!(tree.find("c:"), Some(0));
        let (map, regions) = tree.layout(0, 1.7);
        assert_eq!(regions[0].entry, 1);
        assert!(map.iter().any(|tile| tile.entry == Some(2)));
        assert!(map.iter().any(|tile| tile.entry.is_none()));
        assert_eq!(map.iter().map(|tile| tile.bytes).sum::<u64>(), 1_000_000);
        assert!((map.iter().map(|tile| tile.rect.area()).sum::<f32>() - 1.).abs() < 0.001);
        assert_eq!(tree.rows_in(tree.find(r"C:\Folder").unwrap()).len(), 1);
    }

    #[test]
    fn map_reaches_deep_files_in_small_folders() {
        let row = |path: String, size, is_dir| DiskRow { path, size, is_dir };
        let mut rows = vec![row("C:".into(), 1_000_000, true)];
        let mut path = String::from("C:");
        for depth in 0..64 {
            path.push_str(&format!(r"\folder-{depth}"));
            rows.push(row(path.clone(), 900, true));
        }
        let parent = rows.len() - 1;
        rows.push(row(format!(r"{path}\file.bin"), 900, false));
        rows.push(row(r"C:\other.bin".into(), 999_100, false));

        let tree = VolumeTree::from_rows(rows);
        let tiles = tree.map(0, 3.8);
        let file = tiles
            .iter()
            .find(|tile| tile.entry == Some(parent + 1))
            .unwrap();
        assert_eq!(file.parent, parent);
        assert_eq!(file.bytes, 900);
        assert_eq!(tiles.iter().map(|tile| tile.bytes).sum::<u64>(), 1_000_000);
    }

    #[test]
    fn updates_cached_tree_after_rename_and_removal() {
        let row = |path: &str, size, is_dir| DiskRow {
            path: path.into(),
            size,
            is_dir,
        };
        let mut tree = VolumeTree::from_rows(vec![
            row("C:", 100, true),
            row(r"C:\Users", 70, true),
            row(r"C:\Users\Old", 60, true),
            row(r"C:\Users\Old\data.bin", 60, false),
            row(r"C:\Users\keep.txt", 10, false),
            row(r"C:\other.txt", 30, false),
        ]);

        tree.rename_path(r"C:\Users\Old", "New");
        assert!(tree.find(r"C:\Users\Old\data.bin").is_none());
        assert!(tree.find(r"C:\Users\New\data.bin").is_some());
        assert_eq!(tree.files, 3);

        tree.remove_path(r"C:\Users\New");
        let users = tree.find(r"C:\Users").unwrap();
        assert_eq!(tree.row(users).size, 10);
        assert_eq!(tree.rows_in(users).len(), 1);
        assert!(tree.find(r"C:\Users\New\data.bin").is_none());
        assert_eq!((tree.row(0).size, tree.files, tree.directories), (40, 2, 1));
        assert_eq!(
            tree.layout(0, 3.8)
                .0
                .iter()
                .map(|tile| tile.bytes)
                .sum::<u64>(),
            40
        );
    }
}
