use super::ItemHint;

const APPLE_PREFIXES: &[&str] = &["com.apple.", "AAProfilePicture"];

/// Caches that macOS and Apple's services keep under names without a `com.apple.` prefix.
const APPLE_SERVICE_CACHES: &[&str] = &[
    "Animoji",
    "askpermissiond",
    "CloudKit",
    "FamilyCircle",
    "familycircled",
    "GameKit",
    "GeoServices",
    "mbuseragent",
    "PassKit",
];

/// Folders under Caches that hold state you would miss: `ms-playwright` keeps the browsers
/// Playwright downloaded and the profiles its MCP server signs in with.
const STATEFUL_CACHES: &[&str] = &["ms-playwright"];

/// Why an entry in `~/Library/Caches` should be listed but left unchecked, if it should.
pub fn cache_hint(name: &str) -> Option<ItemHint> {
    if APPLE_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
        || APPLE_SERVICE_CACHES.contains(&name)
    {
        return Some(ItemHint::AppleService);
    }
    if STATEFUL_CACHES.contains(&name) {
        return Some(ItemHint::KeepsState);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apple_caches_are_hinted() {
        assert_eq!(cache_hint("com.apple.Safari"), Some(ItemHint::AppleService));
        assert_eq!(cache_hint("CloudKit"), Some(ItemHint::AppleService));
        assert_eq!(
            cache_hint("AAProfilePicture_1234.png"),
            Some(ItemHint::AppleService)
        );
    }

    #[test]
    fn stateful_caches_are_hinted() {
        assert_eq!(cache_hint("ms-playwright"), Some(ItemHint::KeepsState));
    }

    #[test]
    fn other_caches_are_plain() {
        for name in [
            "Homebrew",
            "com.google.Chrome",
            "pnpm",
            "com.applesauce.app",
        ] {
            assert_eq!(cache_hint(name), None, "{name}");
        }
    }
}
