use super::ItemHint;

/// What decides whether an app can be uninstalled here.
pub struct AppFacts<'a> {
    pub bundle_id: &'a str,
    /// The uid that owns the `.app` folder.
    pub owner_uid: u32,
    pub running: bool,
}

/// Why an app can't be uninstalled here, if it can't. Apple's apps and running apps are left
/// alone, and so are apps owned by root or another account: moving those needs an
/// administrator's password, which only Finder asks for.
pub fn app_block(facts: &AppFacts, my_uid: u32) -> Option<ItemHint> {
    if facts.bundle_id.starts_with("com.apple.") {
        Some(ItemHint::AppleApp)
    } else if facts.running {
        Some(ItemHint::AppRunning)
    } else if facts.owner_uid == 0 {
        Some(ItemHint::AppNeedsAdmin)
    } else if facts.owner_uid != my_uid {
        Some(ItemHint::AppOtherAccount)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: u32 = 502;

    fn facts(bundle_id: &str, owner_uid: u32, running: bool) -> AppFacts<'_> {
        AppFacts {
            bundle_id,
            owner_uid,
            running,
        }
    }

    #[test]
    fn an_app_of_mine_that_is_not_running_can_go() {
        assert_eq!(app_block(&facts("com.spotify.client", ME, false), ME), None);
    }

    #[test]
    fn running_apps_stay() {
        assert_eq!(
            app_block(&facts("com.spotify.client", ME, true), ME),
            Some(ItemHint::AppRunning)
        );
    }

    #[test]
    fn apps_of_root_and_other_accounts_stay() {
        assert_eq!(
            app_block(&facts("com.tinyspeck.slackmacgap", 0, false), ME),
            Some(ItemHint::AppNeedsAdmin)
        );
        assert_eq!(
            app_block(&facts("com.brave.Browser", 501, false), ME),
            Some(ItemHint::AppOtherAccount)
        );
    }

    #[test]
    fn apple_apps_stay_whoever_owns_them() {
        assert_eq!(
            app_block(&facts("com.apple.Safari", 0, false), ME),
            Some(ItemHint::AppleApp)
        );
        assert_eq!(
            app_block(&facts("com.apple.dt.Xcode", ME, false), ME),
            Some(ItemHint::AppleApp)
        );
    }
}
