use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::application::{AppProbe, CategoryScan, ScanRoots};
use crate::domain::{CategoryId, CleanupItem};

/// A throwaway folder standing in for the home folder, with projects under `Code` and apps
/// under `Applications`.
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

    /// Writes a minimal app bundle: an XML Info.plist and an executable of `bytes` bytes.
    pub fn app(&self, relative: &str, bundle_id: &str, name: &str, bytes: usize) {
        let mut dictionary = plist::Dictionary::new();
        dictionary.insert("CFBundleIdentifier".into(), bundle_id.into());
        dictionary.insert("CFBundleName".into(), name.into());
        dictionary.insert("CFBundleShortVersionString".into(), "1.0".into());
        self.dir(&format!("{relative}/Contents"));
        plist::Value::Dictionary(dictionary)
            .to_file_xml(self.path(&format!("{relative}/Contents/Info.plist")))
            .expect("write Info.plist");
        self.file(&format!("{relative}/Contents/MacOS/{name}"), bytes);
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
            application_roots: vec![self.path("Applications")],
            own_identifier: "com.example.osouji".into(),
        }
    }
}

/// The running system as a test wants it: whose uid this is, and what runs (`None` when `ps`
/// is to fail).
pub struct FakeProbe {
    pub uid: u32,
    pub running: Option<Vec<PathBuf>>,
}

impl FakeProbe {
    /// This test's own uid, with nothing running.
    pub fn mine() -> Self {
        Self {
            // SAFETY: getuid takes nothing and cannot fail.
            uid: unsafe { libc::getuid() },
            running: Some(Vec::new()),
        }
    }
}

impl AppProbe for FakeProbe {
    fn my_uid(&self) -> u32 {
        self.uid
    }

    fn running_executables(&self) -> io::Result<Vec<PathBuf>> {
        self.running
            .clone()
            .ok_or_else(|| io::Error::other("ps failed"))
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
        bundle_id: None,
        version: None,
        related: Vec::new(),
        related_bytes: 0,
        size_bytes: 4_000,
        file_count: 1,
        last_modified_ms: None,
        added_ms: None,
        last_used_ms: None,
        default_selected: true,
        removable: true,
        hint: None,
    }
}
