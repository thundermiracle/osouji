use std::path::PathBuf;

use crate::domain::{CategoryId, PathGuard};

/// Folders in the home folder that are never removed, even when a project root lies above them.
const PROTECTED_IN_HOME: &[&str] = &[
    ".config",
    ".gnupg",
    ".ssh",
    "Desktop",
    "Documents",
    "Downloads",
    "Library",
    "Library/Application Support",
    "Library/CloudStorage",
    "Library/Containers",
    "Library/Group Containers",
    "Library/Keychains",
    "Library/Mobile Documents",
    "Movies",
    "Music",
    "Pictures",
    "Public",
];

/// Where Osouji looks: the home folder, or a stand-in for it when testing, and the folders
/// that hold code projects.
#[derive(Clone, Debug)]
pub struct ScanRoots {
    pub home: PathBuf,
    pub project_roots: Vec<PathBuf>,
    /// This app's bundle identifier; its own caches and logs are never listed.
    pub own_identifier: String,
}

impl ScanRoots {
    pub fn caches_dir(&self) -> PathBuf {
        self.home.join("Library/Caches")
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.home.join("Library/Logs")
    }

    /// The folders a category's items must lie inside.
    pub fn roots_for(&self, category: CategoryId) -> Vec<PathBuf> {
        match category {
            CategoryId::AppCaches => vec![self.caches_dir()],
            CategoryId::Logs => vec![self.logs_dir()],
            CategoryId::ProjectArtifacts => self.project_roots.clone(),
        }
    }

    /// A guard that lets through only what lies inside this category's roots.
    pub fn guard_for(&self, category: CategoryId) -> PathGuard {
        let mut protected: Vec<PathBuf> = PROTECTED_IN_HOME
            .iter()
            .map(|relative| self.home.join(relative))
            .collect();
        protected.push(self.home.clone());
        PathGuard::new(self.roots_for(category), protected)
    }

    /// Whether `name`, an entry in Caches or Logs, belongs to this app.
    pub fn is_own(&self, name: &str) -> bool {
        name == self.own_identifier
            || name
                .strip_prefix(&self.own_identifier)
                .is_some_and(|rest| rest.starts_with('.'))
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::domain::GuardError;

    fn roots() -> ScanRoots {
        ScanRoots {
            home: PathBuf::from("/Users/me"),
            project_roots: vec![PathBuf::from("/Users/me/Code")],
            own_identifier: "com.example.osouji".into(),
        }
    }

    #[test]
    fn each_category_is_held_to_its_own_roots() {
        let roots = roots();
        let caches = roots.guard_for(CategoryId::AppCaches);
        assert_eq!(
            caches.check(Path::new("/Users/me/Library/Caches/x")),
            Ok(())
        );
        assert_eq!(
            caches.check(Path::new("/Users/me/Library/Logs/x")),
            Err(GuardError::OutsideAllowedRoots)
        );
        let projects = roots.guard_for(CategoryId::ProjectArtifacts);
        assert_eq!(
            projects.check(Path::new("/Users/me/Code/app/node_modules")),
            Ok(())
        );
        assert_eq!(
            projects.check(Path::new("/Users/me/Library/Caches/x")),
            Err(GuardError::OutsideAllowedRoots)
        );
    }

    #[test]
    fn a_project_root_at_home_still_protects_personal_folders() {
        let roots = ScanRoots {
            project_roots: vec![PathBuf::from("/Users/me")],
            ..roots()
        };
        let guard = roots.guard_for(CategoryId::ProjectArtifacts);
        assert_eq!(
            guard.check(Path::new("/Users/me/Documents")),
            Err(GuardError::ContainsProtectedPath)
        );
        assert_eq!(
            guard.check(Path::new("/Users/me/Library")),
            Err(GuardError::ContainsProtectedPath)
        );
    }

    #[test]
    fn recognizes_its_own_entries() {
        let roots = roots();
        assert!(roots.is_own("com.example.osouji"));
        assert!(roots.is_own("com.example.osouji.helper"));
        assert!(!roots.is_own("com.example.osoujiextra"));
        assert!(!roots.is_own("com.example"));
    }
}
