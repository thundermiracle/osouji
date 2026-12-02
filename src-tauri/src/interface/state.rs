use std::sync::{Arc, Mutex};

use crate::application::{ItemRegistry, ScanRoots};
use crate::infra::environment::Environment;

pub struct AppState {
    pub roots: ScanRoots,
    pub fixture_mode: bool,
    /// Shared with the blocking task that cleans, which outlives a borrowed `State`.
    pub registry: Arc<Mutex<ItemRegistry>>,
}

impl AppState {
    pub fn new(environment: Environment) -> Self {
        Self {
            roots: environment.roots,
            fixture_mode: environment.fixture_mode,
            registry: Arc::default(),
        }
    }
}
