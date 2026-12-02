use std::path::{Component, Path, PathBuf};

/// Why a path may not be removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardError {
    NotAbsolute,
    /// It has a `..` or a leading `.`, so its components don't say where it really is.
    NotNormalized,
    /// It is one of the allowed roots itself, such as `~/Library/Caches`.
    IsAllowedRoot,
    OutsideAllowedRoots,
    /// Removing it would take a protected folder, such as `~/Documents`, with it.
    ContainsProtectedPath,
}

/// Decides from the path alone whether it may be removed: only what lies strictly inside an
/// allowed root, and never a folder that is or holds a protected one. Paths are compared by
/// component, so `/a/bc` is not inside `/a/b`.
#[derive(Clone, Debug)]
pub struct PathGuard {
    allowed_roots: Vec<PathBuf>,
    protected: Vec<PathBuf>,
}

impl PathGuard {
    pub fn new(allowed_roots: Vec<PathBuf>, protected: Vec<PathBuf>) -> Self {
        Self {
            allowed_roots,
            protected,
        }
    }

    pub fn check(&self, path: &Path) -> Result<(), GuardError> {
        if !path.is_absolute() {
            return Err(GuardError::NotAbsolute);
        }
        if path
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::CurDir))
        {
            return Err(GuardError::NotNormalized);
        }
        if self.allowed_roots.iter().any(|root| root == path) {
            return Err(GuardError::IsAllowedRoot);
        }
        if !self.allowed_roots.iter().any(|root| path.starts_with(root)) {
            return Err(GuardError::OutsideAllowedRoots);
        }
        if self
            .protected
            .iter()
            .any(|protected| protected.starts_with(path))
        {
            return Err(GuardError::ContainsProtectedPath);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guard() -> PathGuard {
        PathGuard::new(
            vec![
                PathBuf::from("/Users/me/Library/Caches"),
                PathBuf::from("/Users/me"),
            ],
            vec![
                PathBuf::from("/Users/me/Documents"),
                PathBuf::from("/Users/me/Library/Application Support"),
            ],
        )
    }

    fn caches_only() -> PathGuard {
        PathGuard::new(vec![PathBuf::from("/Users/me/Library/Caches")], vec![])
    }

    #[test]
    fn allows_what_is_inside_a_root() {
        let guard = caches_only();
        assert_eq!(
            guard.check(Path::new("/Users/me/Library/Caches/com.example")),
            Ok(())
        );
        assert_eq!(
            guard.check(Path::new("/Users/me/Library/Caches/com.example/deep/file")),
            Ok(())
        );
    }

    #[test]
    fn refuses_the_root_itself() {
        let guard = caches_only();
        assert_eq!(
            guard.check(Path::new("/Users/me/Library/Caches")),
            Err(GuardError::IsAllowedRoot)
        );
        assert_eq!(
            guard.check(Path::new("/Users/me/Library/Caches/")),
            Err(GuardError::IsAllowedRoot)
        );
    }

    #[test]
    fn refuses_paths_outside_every_root() {
        let guard = caches_only();
        for path in [
            "/Users/me/Documents/thesis",
            "/Users/me/Library",
            "/Users/me/Library/CachesOther/x",
            "/",
        ] {
            assert_eq!(
                guard.check(Path::new(path)),
                Err(GuardError::OutsideAllowedRoots),
                "{path}"
            );
        }
    }

    #[test]
    fn refuses_parent_components_even_when_the_prefix_matches() {
        let guard = caches_only();
        assert_eq!(
            guard.check(Path::new("/Users/me/Library/Caches/../Preferences")),
            Err(GuardError::NotNormalized)
        );
        assert_eq!(
            guard.check(Path::new("/Users/me/Library/Caches/x/../../..")),
            Err(GuardError::NotNormalized)
        );
    }

    #[test]
    fn refuses_relative_paths() {
        assert_eq!(
            caches_only().check(Path::new("Library/Caches/x")),
            Err(GuardError::NotAbsolute)
        );
        assert_eq!(
            caches_only().check(Path::new("./x")),
            Err(GuardError::NotAbsolute)
        );
    }

    #[test]
    fn refuses_protected_folders_and_their_ancestors_inside_a_root() {
        let guard = guard();
        assert_eq!(
            guard.check(Path::new("/Users/me/Documents")),
            Err(GuardError::ContainsProtectedPath)
        );
        assert_eq!(
            guard.check(Path::new("/Users/me/Library")),
            Err(GuardError::ContainsProtectedPath)
        );
        assert_eq!(
            guard.check(Path::new("/Users/me/Code/app/node_modules")),
            Ok(())
        );
    }
}
