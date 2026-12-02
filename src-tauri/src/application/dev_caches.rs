use std::fs;
use std::path::{Path, PathBuf};

use super::ScanRoots;
use crate::domain::{FIXED_DEV_CACHES, ItemHint, library_cache, xdg_cache};
use crate::infra::listing;

/// A dev tool's cache found on disk, before its size is known.
pub struct DevCache {
    pub path: PathBuf,
    pub tool: Option<&'static str>,
    pub hint: Option<ItemHint>,
}

/// The dev caches under `roots.home`: the fixed ones that exist, dev tools' folders in
/// `~/Library/Caches`, and every folder in `~/.cache`.
pub fn find(roots: &ScanRoots) -> Vec<DevCache> {
    let fixed = FIXED_DEV_CACHES.iter().filter_map(|rule| {
        let path = roots.home.join(rule.path);
        fs::symlink_metadata(&path).is_ok().then_some(DevCache {
            path,
            tool: Some(rule.tool),
            hint: rule.hint,
        })
    });
    let in_library = children(&roots.caches_dir())
        .into_iter()
        .filter_map(|path| {
            let cache = library_cache(file_name(&path)?)?;
            Some(DevCache {
                path,
                tool: Some(cache.tool),
                hint: cache.hint,
            })
        });
    let in_xdg = children(&roots.xdg_cache_dir())
        .into_iter()
        .filter_map(|path| {
            let (tool, hint) = xdg_cache(file_name(&path)?);
            Some(DevCache { path, tool, hint })
        });
    fixed.chain(in_library).chain(in_xdg).collect()
}

/// Whether `path` is where `find` would look for a dev cache.
pub fn is_dev_cache(roots: &ScanRoots, path: &Path) -> bool {
    if FIXED_DEV_CACHES
        .iter()
        .any(|rule| roots.home.join(rule.path) == path)
    {
        return true;
    }
    let (Some(parent), Some(name)) = (path.parent(), file_name(path)) else {
        return false;
    };
    (parent == roots.caches_dir() && library_cache(name).is_some())
        || parent == roots.xdg_cache_dir()
}

fn children(dir: &Path) -> Vec<PathBuf> {
    listing::visible_children(dir).unwrap_or_default()
}

fn file_name(path: &Path) -> Option<&str> {
    path.file_name()?.to_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::Fixture;

    #[test]
    fn recognizes_only_the_places_it_scans() {
        let fixture = Fixture::new();
        let roots = fixture.roots();
        for cache in [
            ".npm/_cacache",
            "Library/pnpm/store",
            "Library/Caches/Homebrew",
            ".cache/anything",
        ] {
            assert!(is_dev_cache(&roots, &fixture.path(cache)), "{cache}");
        }
        for other in [
            ".npm",
            ".npm/_cacache/content-v2",
            ".cargo/bin",
            "Library/Caches/com.google.Chrome",
            ".cache",
            ".cache/uv/archive-v0",
        ] {
            assert!(!is_dev_cache(&roots, &fixture.path(other)), "{other}");
        }
    }
}
