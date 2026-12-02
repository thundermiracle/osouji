use super::ItemHint;

/// What decides whether an app can be uninstalled here.
pub struct AppFacts<'a> {
    pub bundle_id: &'a str,
    /// The uid that owns the `.app` folder.
    pub owner_uid: u32,
    /// Whether that uid is an account on this Mac. One a migration from another Mac left, or
    /// one whose account was deleted, isn't.
    pub owner_has_account: bool,
    pub running: bool,
}

/// What stands in the way of uninstalling an app, if anything. Apple's apps, running apps and
/// other accounts' apps are left alone. An app root owns, or a uid no account on this Mac has,
/// can go once an administrator allows it, which Finder asks for; `AppNeedsAdmin` says so.
pub fn app_block(facts: &AppFacts, my_uid: u32) -> Option<ItemHint> {
    if facts.bundle_id.starts_with("com.apple.") {
        Some(ItemHint::AppleApp)
    } else if facts.running {
        Some(ItemHint::AppRunning)
    } else if facts.owner_uid == 0 || !facts.owner_has_account {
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
            owner_has_account: true,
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
    fn apps_of_root_need_an_administrator_and_other_accounts_apps_stay() {
        assert_eq!(
            app_block(&facts("com.tinyspeck.slackmacgap", 0, false), ME),
            Some(ItemHint::AppNeedsAdmin)
        );
        assert_eq!(
            app_block(&facts("com.brave.Browser", 503, false), ME),
            Some(ItemHint::AppOtherAccount)
        );
    }

    #[test]
    fn apps_of_a_uid_no_account_has_need_an_administrator() {
        let left_by_a_migration = AppFacts {
            owner_has_account: false,
            ..facts("com.brave.Browser", 501, false)
        };
        assert_eq!(
            app_block(&left_by_a_migration, ME),
            Some(ItemHint::AppNeedsAdmin)
        );
        let running = AppFacts {
            owner_has_account: false,
            ..facts("com.raycast.macos", 501, true)
        };
        assert_eq!(app_block(&running, ME), Some(ItemHint::AppRunning));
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
