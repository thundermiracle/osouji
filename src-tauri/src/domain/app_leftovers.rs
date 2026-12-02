/// The folders in `~/Library` that an app's own files are looked for in, directly inside each.
pub const LEFTOVER_DIRS: &[&str] = &[
    "Application Support",
    "Caches",
    "Cookies",
    "HTTPStorages",
    "LaunchAgents",
    "Logs",
    "Preferences",
    "Saved Application State",
    "WebKit",
];

/// Where an app keeps files named after its bundle identifier, relative to `~/Library`.
const BY_BUNDLE_ID: &[&str] = &[
    "Application Support/{}",
    "Caches/{}",
    "Cookies/{}.binarycookies",
    "HTTPStorages/{}",
    "HTTPStorages/{}.binarycookies",
    "LaunchAgents/{}.plist",
    "Logs/{}",
    "Preferences/{}.plist",
    "Saved Application State/{}.savedState",
    "WebKit/{}",
];

/// Where an app keeps folders named after itself, relative to `~/Library`.
const BY_NAME: &[&str] = &["Application Support/{}", "Logs/{}"];

/// Vendor folders several apps share, so a match by one app's name proves nothing.
const SHARED_NAMES: &[&str] = &[
    "Adobe",
    "Apple",
    "Google",
    "JetBrains",
    "Microsoft",
    "Mozilla",
];

/// The places, relative to `~/Library`, where an app with this bundle identifier and name
/// may have left files: exact matches only, never a pattern.
pub fn leftover_candidates(bundle_id: &str, name: &str) -> Vec<String> {
    let mut candidates = Vec::new();
    if is_plain_component(bundle_id) {
        candidates.extend(
            BY_BUNDLE_ID
                .iter()
                .map(|pattern| pattern.replace("{}", bundle_id)),
        );
    }
    if is_plain_component(name) && name != bundle_id && !SHARED_NAMES.contains(&name) {
        candidates.extend(BY_NAME.iter().map(|pattern| pattern.replace("{}", name)));
    }
    candidates
}

/// One path component that can't climb out of or hide in the folder it names.
fn is_plain_component(value: &str) -> bool {
    !value.is_empty() && !value.starts_with('.') && !value.contains('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_bundle_id_and_the_name_exactly() {
        let candidates = leftover_candidates("com.spotify.client", "Spotify");
        assert!(candidates.contains(&"Caches/com.spotify.client".to_owned()));
        assert!(candidates.contains(&"Preferences/com.spotify.client.plist".to_owned()));
        assert!(candidates.contains(&"Application Support/Spotify".to_owned()));
        assert!(candidates.iter().all(|candidate| {
            LEFTOVER_DIRS
                .iter()
                .any(|dir| candidate.starts_with(&format!("{dir}/")))
        }));
    }

    #[test]
    fn skips_names_that_could_climb_out_or_are_shared() {
        assert!(leftover_candidates("..", "..").is_empty());
        assert!(leftover_candidates("a/b", ".hidden").is_empty());
        assert_eq!(
            leftover_candidates("com.google.Chrome", "Google")
                .iter()
                .filter(|candidate| candidate.ends_with("/Google"))
                .count(),
            0
        );
    }
}
