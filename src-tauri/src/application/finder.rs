use std::path::Path;
use std::time::Duration;

use super::cleaner::{Failure, FailureReason};
use super::{Tool, Tools};

/// The AppleScript that has Finder delete what it's given. The paths come as arguments, never
/// as part of the script. AppleScript waits two minutes for Finder unless told otherwise, which
/// a password sheet left open outlasts, so it waits ten.
const SCRIPT: &[&str] = &[
    "on run argv",
    "set targets to {}",
    "repeat with target in argv",
    "set end of targets to (POSIX file (contents of target)) as alias",
    "end repeat",
    "with timeout of 600 seconds",
    "tell application \"Finder\" to delete targets",
    "end timeout",
    "end run",
];

/// A little longer than the script itself waits.
const WAIT: Duration = Duration::from_secs(660);

/// Has Finder put `paths` in the Trash, all in one go, so an administrator's password is asked
/// for once. Finder asks for it when a path needs it, and the Trash can put them back.
pub fn trash(paths: &[&Path], tools: &dyn Tools) -> Result<(), Failure> {
    let mut args: Vec<&str> = SCRIPT.iter().flat_map(|line| ["-e", *line]).collect();
    for path in paths {
        let path = path.to_str().ok_or((
            FailureReason::Failed,
            Some("its path isn't UTF-8".to_owned()),
        ))?;
        args.push(path);
    }
    let output = tools
        .run(Tool::Osascript, &args, WAIT)
        .map_err(|error| (FailureReason::Failed, Some(error.to_string())))?;
    if output.success {
        return Ok(());
    }
    // Such as "execution error: Finder got an error: User canceled. (-128)".
    let detail = output.stderr.trim().to_owned();
    let reason = if detail.contains("(-128)") {
        FailureReason::Cancelled
    } else if detail.contains("(-1743)") {
        FailureReason::AutomationDenied
    } else {
        FailureReason::Failed
    };
    Err((reason, Some(detail)))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::test_support::FakeTools;

    #[test]
    fn passes_the_paths_as_arguments_not_inside_the_script() {
        let tools = FakeTools::default().answer("osascript", "");
        let odd = PathBuf::from("/Applications/Say \"hi\" & rm -rf ~.app");

        trash(&[Path::new("/Applications/Foo.app"), &odd], &tools).expect("trashed");

        let call = tools.calls().pop().expect("ran osascript");
        assert!(call.ends_with(" /Applications/Foo.app /Applications/Say \"hi\" & rm -rf ~.app"));
        assert!(call.contains("tell application \"Finder\" to delete targets"));
        assert!(call.contains("with timeout of 600 seconds"));
    }

    #[test]
    fn says_whether_the_password_was_cancelled_or_finder_may_not_be_asked() {
        let cancelled = FakeTools::default().refuse(
            "osascript",
            "47:180: execution error: Finder got an error: User canceled. (-128)",
        );
        let denied = FakeTools::default().refuse(
            "osascript",
            "execution error: Not authorized to send Apple events to Finder. (-1743)",
        );
        let other = FakeTools::default().refuse("osascript", "execution error: (-10000)");
        let app = [Path::new("/Applications/Foo.app")];

        assert_eq!(
            trash(&app, &cancelled).map_err(|(reason, _)| reason),
            Err(FailureReason::Cancelled)
        );
        assert_eq!(
            trash(&app, &denied).map_err(|(reason, _)| reason),
            Err(FailureReason::AutomationDenied)
        );
        assert_eq!(
            trash(&app, &other).map_err(|(reason, _)| reason),
            Err(FailureReason::Failed)
        );
    }
}
