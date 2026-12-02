use std::collections::HashMap;
use std::path::PathBuf;

use crate::domain::{CategoryId, CleanupItem};

/// What the last scan of each category found. Cleaning and revealing act only on items listed
/// here, so the window can't ask for a path that no scan produced.
#[derive(Debug, Default)]
pub struct ItemRegistry {
    items: HashMap<String, RegisteredItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisteredItem {
    pub path: PathBuf,
    pub category: CategoryId,
    pub size_bytes: u64,
    /// For apps: the bundle identifier the scan read, and the leftovers it showed the user.
    pub bundle_id: Option<String>,
    pub related: Vec<PathBuf>,
    pub related_bytes: u64,
}

impl ItemRegistry {
    /// Replaces what an earlier scan of `category` found with `items`.
    pub fn replace_category(&mut self, category: CategoryId, items: &[CleanupItem]) {
        self.items.retain(|_, item| item.category != category);
        for item in items {
            self.items.insert(
                item.id.clone(),
                RegisteredItem {
                    path: PathBuf::from(&item.path),
                    category,
                    size_bytes: item.size_bytes,
                    bundle_id: item.bundle_id.clone(),
                    related: item.related.iter().map(PathBuf::from).collect(),
                    related_bytes: item.related_bytes,
                },
            );
        }
    }

    pub fn get(&self, id: &str) -> Option<&RegisteredItem> {
        self.items.get(id)
    }

    pub fn forget(&mut self, id: &str) {
        self.items.remove(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::unscanned_item as item;

    #[test]
    fn a_new_scan_replaces_only_its_own_category() {
        let mut registry = ItemRegistry::default();
        registry.replace_category(
            CategoryId::AppCaches,
            &[item(CategoryId::AppCaches, "/c/a")],
        );
        registry.replace_category(CategoryId::Logs, &[item(CategoryId::Logs, "/l/a")]);
        registry.replace_category(
            CategoryId::AppCaches,
            &[item(CategoryId::AppCaches, "/c/b")],
        );

        assert!(registry.get("/c/a").is_none());
        assert!(registry.get("/c/b").is_some());
        assert!(registry.get("/l/a").is_some());
    }
}
