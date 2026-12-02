use std::collections::HashSet;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use walkdir::WalkDir;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskUsage {
    /// What the files take on disk (allocated blocks, as `du` counts), not their length.
    pub bytes: u64,
    pub files: u64,
    /// The newest modification time of any file inside, in milliseconds since the Unix epoch.
    pub newest_modified_ms: Option<i64>,
}

/// Adds up what `path` takes on disk. Symbolic links are counted as links, never followed, a
/// file with several hard links is counted once, other volumes mounted inside are skipped, and
/// entries that can't be read are left out.
pub fn measure(path: &Path) -> DiskUsage {
    let mut usage = DiskUsage::default();
    let mut seen_inodes = HashSet::new();
    let walker = WalkDir::new(path)
        .follow_links(false)
        .follow_root_links(false)
        .same_file_system(true);
    for entry in walker.into_iter().flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_dir()
            && metadata.nlink() > 1
            && !seen_inodes.insert((metadata.dev(), metadata.ino()))
        {
            continue;
        }
        usage.bytes += metadata.blocks() * 512;
        if !metadata.is_dir() {
            usage.files += 1;
            let modified_ms = metadata.mtime() * 1000 + metadata.mtime_nsec() / 1_000_000;
            usage.newest_modified_ms = Some(
                usage
                    .newest_modified_ms
                    .map_or(modified_ms, |newest| newest.max(modified_ms)),
            );
        }
    }
    usage
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::test_support::Fixture;

    #[test]
    fn counts_allocated_blocks_of_every_file() {
        let fixture = Fixture::new();
        fixture.file("cache/a.bin", 10_000);
        fixture.file("cache/sub/b.bin", 5_000);

        let usage = measure(&fixture.path("cache"));

        assert!(usage.bytes >= 15_000, "{usage:?}");
        assert_eq!(usage.files, 2);
        assert!(usage.newest_modified_ms.is_some());
    }

    #[test]
    fn counts_a_hard_linked_file_once() {
        let fixture = Fixture::new();
        fixture.file("cache/a.bin", 40_000);
        let single = measure(&fixture.path("cache"));
        fs::hard_link(fixture.path("cache/a.bin"), fixture.path("cache/b.bin")).expect("link");

        let linked = measure(&fixture.path("cache"));

        assert_eq!(linked.bytes, single.bytes);
    }

    #[test]
    fn does_not_follow_symbolic_links() {
        let fixture = Fixture::new();
        fixture.file("elsewhere/big.bin", 500_000);
        fixture.dir("cache");
        symlink(fixture.path("elsewhere"), fixture.path("cache/link")).expect("symlink");
        symlink(fixture.path("elsewhere"), fixture.path("root-link")).expect("symlink");

        assert!(measure(&fixture.path("cache")).bytes < 500_000);
        assert!(measure(&fixture.path("root-link")).bytes < 500_000);
    }

    #[test]
    fn measures_a_single_file() {
        let fixture = Fixture::new();
        fixture.file("report.ips", 3_000);

        let usage = measure(&fixture.path("report.ips"));

        assert!(usage.bytes >= 3_000);
        assert_eq!(usage.files, 1);
    }

    #[test]
    fn a_missing_path_takes_nothing() {
        let fixture = Fixture::new();

        assert_eq!(measure(&fixture.path("nope")), DiskUsage::default());
    }
}
