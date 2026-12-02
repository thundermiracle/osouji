use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::application::{CategoryScan, ScanRoots};
use crate::domain::{CategoryId, CleanupItem};

/// A throwaway folder standing in for the home folder, with projects under `Code`.
pub struct Fixture {
    dir: TempDir,
}

impl Fixture {
    pub fn new() -> Self {
        Self {
            dir: tempfile::tempdir().expect("temp dir"),
        }
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        if relative.is_empty() {
            self.dir.path().to_path_buf()
        } else {
            self.dir.path().join(relative)
        }
    }

    /// Writes a file of `bytes` bytes, creating the folders above it.
    pub fn file(&self, relative: &str, bytes: usize) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("create folders");
        fs::write(path, vec![7u8; bytes]).expect("write file");
    }

    pub fn dir(&self, relative: &str) {
        fs::create_dir_all(self.path(relative)).expect("create folder");
    }

    pub fn exists(&self, relative: &str) -> bool {
        fs::symlink_metadata(self.path(relative)).is_ok()
    }

    /// `path` relative to the fixture's root.
    pub fn relative(&self, path: &str) -> String {
        Path::new(path)
            .strip_prefix(self.dir.path())
            .expect("inside the fixture")
            .to_string_lossy()
            .into_owned()
    }

    pub fn roots(&self) -> ScanRoots {
        ScanRoots {
            home: self.path(""),
            project_roots: vec![self.path("Code")],
            own_identifier: "com.example.osouji".into(),
        }
    }
}

pub fn item_named<'a>(scan: &'a CategoryScan, name: &str) -> &'a CleanupItem {
    scan.items
        .iter()
        .find(|item| item.name == name)
        .unwrap_or_else(|| panic!("no item named {name}"))
}

/// An item no scan produced, for checking what happens when one turns up anyway.
pub fn unscanned_item(category: CategoryId, path: &str) -> CleanupItem {
    CleanupItem {
        id: path.into(),
        category,
        path: path.into(),
        name: Path::new(path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        project: None,
        tool: None,
        size_bytes: 4_000,
        file_count: 1,
        last_modified_ms: None,
        added_ms: None,
        default_selected: true,
        hint: None,
    }
}
