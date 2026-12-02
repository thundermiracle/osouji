use std::cell::RefCell;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tempfile::TempDir;

use crate::application::{AppProbe, CategoryScan, ScanRoots, Tool, ToolOutput, Tools};
use crate::domain::{CategoryId, CleanupItem};

/// A throwaway folder standing in for the home folder, with projects under `Code`, apps under
/// `Applications` and the temporary folder at `tmp`.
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
            temp_dir: self.path("tmp"),
            own_identifier: "com.example.osouji".into(),
        }
    }
}

/// The running system as a test wants it: whose uid this is, what runs (`None` when `ps` is to
/// fail), which paths root owns, as a test can't make them so, and which uids have no account.
pub struct FakeProbe {
    pub uid: u32,
    pub running: Option<Vec<PathBuf>>,
    pub root_owned: Vec<PathBuf>,
    pub gone_accounts: Vec<u32>,
}

impl FakeProbe {
    /// This test's own uid, with nothing running.
    pub fn mine() -> Self {
        Self {
            // SAFETY: getuid takes nothing and cannot fail.
            uid: unsafe { libc::getuid() },
            running: Some(Vec::new()),
            root_owned: Vec::new(),
            gone_accounts: Vec::new(),
        }
    }
}

impl AppProbe for FakeProbe {
    fn my_uid(&self) -> u32 {
        self.uid
    }

    fn owner_uid(&self, path: &Path) -> u32 {
        if self.root_owned.iter().any(|owned| owned == path) {
            0
        } else {
            fs::symlink_metadata(path).map_or(0, |metadata| metadata.uid())
        }
    }

    fn has_account(&self, uid: u32) -> bool {
        !self.gone_accounts.contains(&uid)
    }

    fn running_executables(&self) -> io::Result<Vec<PathBuf>> {
        self.running
            .clone()
            .ok_or_else(|| io::Error::other("ps failed"))
    }
}

/// Tools that answer from a script: a command line (the tool's name and its arguments) gets the
/// answer for the longest start it matches, and one nothing answers counts as not installed.
#[derive(Default)]
pub struct FakeTools {
    answers: Vec<(String, ToolOutput)>,
    calls: RefCell<Vec<String>>,
}

impl FakeTools {
    /// Succeeds, printing `stdout`, for command lines that start with `command`.
    pub fn answer(mut self, command: &str, stdout: &str) -> Self {
        self.answers.push((
            command.to_owned(),
            ToolOutput {
                success: true,
                stdout: stdout.to_owned(),
                stderr: String::new(),
            },
        ));
        self
    }

    /// Fails, printing `stderr`, for command lines that start with `command`.
    pub fn refuse(mut self, command: &str, stderr: &str) -> Self {
        self.answers.push((
            command.to_owned(),
            ToolOutput {
                success: false,
                stdout: String::new(),
                stderr: stderr.to_owned(),
            },
        ));
        self
    }

    /// Every command line run so far, in order.
    pub fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl Tools for FakeTools {
    fn run(&self, tool: Tool, args: &[&str], _timeout: Duration) -> io::Result<ToolOutput> {
        let line = std::iter::once(tool.name())
            .chain(args.iter().copied())
            .collect::<Vec<_>>()
            .join(" ");
        self.calls.borrow_mut().push(line.clone());
        self.answers
            .iter()
            .filter(|(start, _)| line.starts_with(start.as_str()))
            .max_by_key(|(start, _)| start.len())
            .map(|(_, output)| output.clone())
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
    }
}

/// What `hdiutil info -plist` prints with these images attached, each given by its file and the
/// device of its whole disk, with one mounted volume.
pub fn hdiutil_info(images: &[(&str, &str)]) -> String {
    let images: String = images
        .iter()
        .map(|(file, device)| {
            format!(
                "<dict><key>image-path</key><string>{file}</string>\
                 <key>system-entities</key><array>\
                 <dict><key>dev-entry</key><string>{device}</string></dict>\
                 <dict><key>dev-entry</key><string>{device}s1</string>\
                 <key>mount-point</key><string>/Volumes/Image</string></dict>\
                 </array></dict>"
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <plist version=\"1.0\"><dict><key>images</key><array>{images}</array></dict></plist>"
    )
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
        command: None,
    }
}
