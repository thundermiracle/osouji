mod artifact_rule;
mod cache_policy;
mod category;
mod cleanup_item;
mod delete_mode;
mod path_guard;

pub use artifact_rule::{ArtifactRule, artifact_rule_for};
pub use cache_policy::cache_hint;
pub use category::CategoryId;
pub use cleanup_item::{CleanupItem, ItemHint};
pub use delete_mode::DeleteMode;
#[cfg(test)]
pub use path_guard::GuardError;
pub use path_guard::PathGuard;
