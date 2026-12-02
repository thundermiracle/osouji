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

/// Why an entry in `~/Library/Caches` should be listed but left unchecked, if it should.
pub fn cache_hint(name: &str) -> Option<ItemHint> {
    let apple = APPLE_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
        || APPLE_SERVICE_CACHES.contains(&name);
    apple.then_some(ItemHint::AppleService)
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
    fn other_caches_are_plain() {
        for name in ["com.google.Chrome", "Firefox", "com.applesauce.app"] {
            assert_eq!(cache_hint(name), None, "{name}");
        }
    }
}
