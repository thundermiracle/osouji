use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use crate::application::{ItemRegistry, ScanRoots};
use crate::infra::environment::Environment;

pub struct AppState {
    /// Where to look; the user changes the project folders while the app runs.
    pub roots: RwLock<ScanRoots>,
    pub settings_path: PathBuf,
    pub fixture_mode: bool,
    /// Shared with the blocking task that cleans, which outlives a borrowed `State`.
    pub registry: Arc<Mutex<ItemRegistry>>,
}

impl AppState {
    pub fn new(environment: Environment) -> Self {
        Self {
            roots: RwLock::new(environment.roots),
            settings_path: environment.settings_path,
            fixture_mode: environment.fixture_mode,
            registry: Arc::default(),
        }
    }

    /// Where to look, as it is now.
    pub fn roots(&self) -> ScanRoots {
        self.roots
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
