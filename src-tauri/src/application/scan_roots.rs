use std::path::{Path, PathBuf};

use crate::domain::{CategoryId, FIXED_DEV_CACHES, LEFTOVER_DIRS, PathGuard};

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

/// Where Osouji looks: the home folder, or a stand-in for it when testing, the folders that
/// hold code projects, the folders apps are installed in, and the temporary folder.
#[derive(Clone, Debug)]
pub struct ScanRoots {
    pub home: PathBuf,
    pub project_roots: Vec<PathBuf>,
    pub application_roots: Vec<PathBuf>,
    /// The user's temporary folder (`$TMPDIR`), where updaters leave their downloads.
    pub temp_dir: PathBuf,
    /// This app's bundle identifier; its own caches, logs and bundle are never listed.
    pub own_identifier: String,
}

impl ScanRoots {
    pub fn library_dir(&self) -> PathBuf {
        self.home.join("Library")
    }

    pub fn caches_dir(&self) -> PathBuf {
        self.home.join("Library/Caches")
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.home.join("Library/Logs")
    }

    pub fn downloads_dir(&self) -> PathBuf {
        self.home.join("Downloads")
    }

    pub fn xdg_cache_dir(&self) -> PathBuf {
        self.home.join(".cache")
    }

    /// Where each Chrome keeps its profiles and what it downloaded, its AI model among them.
    pub fn chrome_dir(&self) -> PathBuf {
        self.home.join("Library/Application Support/Google")
    }

    /// The folders a category's items must lie inside.
    pub fn roots_for(&self, category: CategoryId) -> Vec<PathBuf> {
        match category {
            CategoryId::AppCaches => vec![self.caches_dir()],
            CategoryId::DevCaches => self.dev_cache_roots(),
            CategoryId::Logs => vec![self.logs_dir()],
            CategoryId::ProjectArtifacts => self.project_roots.clone(),
            CategoryId::Downloads => vec![self.downloads_dir()],
            CategoryId::Applications => self.application_roots.clone(),
            // Docker keeps its items in its own disk image, not in folders Osouji looks in.
            CategoryId::Docker => Vec::new(),
            CategoryId::Leftovers => vec![self.temp_dir.clone(), self.chrome_dir()],
        }
    }

    /// The folders that hold the fixed dev caches, then `~/Library/Caches` and `~/.cache`.
    fn dev_cache_roots(&self) -> Vec<PathBuf> {
        let parents = FIXED_DEV_CACHES
            .iter()
            .filter_map(|rule| self.home.join(rule.path).parent().map(Path::to_path_buf));
        let mut roots: Vec<PathBuf> = Vec::new();
        for root in parents.chain([self.caches_dir(), self.xdg_cache_dir()]) {
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
        roots
    }

    /// A guard that lets through only what lies inside this category's roots.
    pub fn guard_for(&self, category: CategoryId) -> PathGuard {
        PathGuard::new(self.roots_for(category), self.protected())
    }

    /// A guard for an app's leftovers: only what lies inside the `~/Library` folders they are
    /// looked for in.
    pub fn leftover_guard(&self) -> PathGuard {
        let library = self.library_dir();
        PathGuard::new(
            LEFTOVER_DIRS.iter().map(|dir| library.join(dir)).collect(),
            self.protected(),
        )
    }

    fn protected(&self) -> Vec<PathBuf> {
        let mut protected: Vec<PathBuf> = PROTECTED_IN_HOME
            .iter()
            .map(|relative| self.home.join(relative))
            .collect();
        protected.push(self.home.clone());
        protected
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
            application_roots: vec![
                PathBuf::from("/Applications"),
                PathBuf::from("/Users/me/Applications"),
            ],
            temp_dir: PathBuf::from("/var/folders/xy/abc/T"),
            own_identifier: "com.example.osouji".into(),
        }
    }

    #[test]
    fn leftovers_are_held_to_the_temporary_folder_and_chromes_folder() {
        let roots = roots();
        let guard = roots.guard_for(CategoryId::Leftovers);
        assert_eq!(
            guard.check(Path::new("/var/folders/xy/abc/T/kiro-cli-downloadAB12CD")),
            Ok(())
        );
        assert_eq!(
            guard.check(Path::new(
                "/Users/me/Library/Application Support/Google/Chrome/OptGuideOnDeviceModel"
            )),
            Ok(()),
            "inside Application Support, which only its ancestors can't be"
        );
        assert_eq!(
            guard.check(Path::new("/Users/me/Library/Application Support/Google")),
            Err(GuardError::IsAllowedRoot)
        );
        assert_eq!(
            guard.check(Path::new("/Users/me/Library/Application Support/Slack")),
            Err(GuardError::OutsideAllowedRoots)
        );
    }

    #[test]
    fn apps_and_their_leftovers_have_their_own_roots() {
        let roots = roots();
        let apps = roots.guard_for(CategoryId::Applications);
        assert_eq!(apps.check(Path::new("/Applications/Foo.app")), Ok(()));
        assert_eq!(
            apps.check(Path::new("/Applications")),
            Err(GuardError::IsAllowedRoot)
        );
        assert_eq!(
            apps.check(Path::new("/System/Applications/Mail.app")),
            Err(GuardError::OutsideAllowedRoots)
        );
        let leftovers = roots.leftover_guard();
        assert_eq!(
            leftovers.check(Path::new("/Users/me/Library/Application Support/Foo")),
            Ok(())
        );
        assert_eq!(
            leftovers.check(Path::new("/Users/me/Library/Application Support")),
            Err(GuardError::IsAllowedRoot)
        );
        assert_eq!(
            leftovers.check(Path::new("/Users/me/Library/Keychains/login.keychain-db")),
            Err(GuardError::OutsideAllowedRoots)
        );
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
    fn dev_caches_and_downloads_are_held_to_their_folders() {
        let roots = roots();
        let dev = roots.guard_for(CategoryId::DevCaches);
        assert_eq!(dev.check(Path::new("/Users/me/.npm/_cacache")), Ok(()));
        assert_eq!(dev.check(Path::new("/Users/me/.cache/uv")), Ok(()));
        assert_eq!(
            dev.check(Path::new("/Users/me/.npm")),
            Err(GuardError::IsAllowedRoot)
        );
        assert_eq!(
            dev.check(Path::new("/Users/me/.ssh/id_ed25519")),
            Err(GuardError::OutsideAllowedRoots)
        );
        let downloads = roots.guard_for(CategoryId::Downloads);
        assert_eq!(
            downloads.check(Path::new("/Users/me/Downloads/app.dmg")),
            Ok(())
        );
        assert_eq!(
            downloads.check(Path::new("/Users/me/Downloads")),
            Err(GuardError::IsAllowedRoot)
        );
        assert_eq!(
            downloads.check(Path::new("/Users/me/Documents/app.dmg")),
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
