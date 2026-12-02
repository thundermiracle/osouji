use std::fs;
use std::io;
use std::path::Path;

use trash::TrashContext;
use trash::macos::{DeleteMethod, TrashContextExtMacos};

use crate::application::Remover;
use crate::domain::DeleteMode;

/// Removes paths for real: into the Trash, or deleted outright.
pub struct SystemRemover;

impl Remover for SystemRemover {
    fn remove(&self, path: &Path, mode: DeleteMode) -> io::Result<()> {
        match mode {
            DeleteMode::Trash => move_to_trash(path),
            DeleteMode::Permanent => delete(path),
        }
    }
}

/// Moves `path` (a link itself, not what it points to) to the Trash with `NSFileManager`.
/// The crate's default asks Finder through AppleScript, which needs Automation permission and
/// is slow per item; the cost is that Finder's "Put Back" isn't offered for these items.
fn move_to_trash(path: &Path) -> io::Result<()> {
    let mut context = TrashContext::default();
    context.set_delete_method(DeleteMethod::NsFileManager);
    context.delete(path).map_err(|error| {
        let description = error.to_string();
        // NSFileWriteNoPermissionError is 513; the crate passes only the error's text along.
        let kind = if description.contains("Code=513") || description.contains("permission") {
            io::ErrorKind::PermissionDenied
        } else {
            io::ErrorKind::Other
        };
        io::Error::new(kind, description)
    })
}

/// Deletes `path` for good. `remove_dir_all` doesn't follow symbolic links inside it.
fn delete(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::test_support::Fixture;

    #[test]
    fn deletes_folders_and_files_for_good() {
        let fixture = Fixture::new();
        fixture.file("Library/Caches/app/deep/data", 1_000);
        fixture.file("Library/Logs/one.log", 1_000);

        SystemRemover
            .remove(&fixture.path("Library/Caches/app"), DeleteMode::Permanent)
            .expect("folder");
        SystemRemover
            .remove(&fixture.path("Library/Logs/one.log"), DeleteMode::Permanent)
            .expect("file");

        assert!(!fixture.exists("Library/Caches/app"));
        assert!(!fixture.exists("Library/Logs/one.log"));
    }

    #[test]
    fn deletes_a_link_without_touching_its_target() {
        let fixture = Fixture::new();
        fixture.file("Documents/keep.txt", 1_000);
        fixture.dir("Library/Caches");
        symlink(
            fixture.path("Documents"),
            fixture.path("Library/Caches/link"),
        )
        .expect("symlink");

        SystemRemover
            .remove(&fixture.path("Library/Caches/link"), DeleteMode::Permanent)
            .expect("link");

        assert!(!fixture.exists("Library/Caches/link"));
        assert!(fixture.exists("Documents/keep.txt"));
    }

    /// Moves a throwaway folder into the real Trash, so it only runs when asked for:
    /// `cargo test -- --ignored moves_a_folder_to_the_trash`.
    #[test]
    #[ignore = "puts a test folder in the user's Trash"]
    fn moves_a_folder_to_the_trash() {
        let fixture = Fixture::new();
        fixture.file("osouji-trash-test/data", 1_000);

        SystemRemover
            .remove(&fixture.path("osouji-trash-test"), DeleteMode::Trash)
            .expect("trash");

        assert!(!fixture.exists("osouji-trash-test"));
    }
}
