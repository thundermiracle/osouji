use std::io;
use std::mem::MaybeUninit;
use std::path::PathBuf;
use std::process::Command;
use std::ptr;

use crate::application::AppProbe;

/// Room for an account's name, home folder and shell, which getpwuid_r writes.
const ACCOUNT_BUFFER: usize = 16 * 1024;

/// The real system: this process's uid, the accounts the directory knows, and what `ps` says is
/// running for every account.
pub struct SystemProbe;

impl AppProbe for SystemProbe {
    fn my_uid(&self) -> u32 {
        // SAFETY: getuid takes nothing and cannot fail.
        unsafe { libc::getuid() }
    }

    fn has_account(&self, uid: u32) -> bool {
        let mut account = MaybeUninit::<libc::passwd>::uninit();
        let mut buffer = vec![0 as libc::c_char; ACCOUNT_BUFFER];
        let mut found = ptr::null_mut();
        // SAFETY: the account and the buffer outlive the call, which writes the account into
        // them and points `found` at it, or leaves `found` null when no account has `uid`.
        let status = unsafe {
            libc::getpwuid_r(
                uid,
                account.as_mut_ptr(),
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut found,
            )
        };
        // An error doesn't say the account is gone.
        status != 0 || !found.is_null()
    }

    fn running_executables(&self) -> io::Result<Vec<PathBuf>> {
        let output = Command::new("/bin/ps").args(["-axo", "comm="]).output()?;
        if !output.status.success() {
            return Err(io::Error::other("ps failed"));
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with('/'))
            .map(PathBuf::from)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_running_executables_by_path() {
        let executables = SystemProbe.running_executables().expect("ps");

        assert!(!executables.is_empty());
        assert!(executables.iter().all(|path| path.is_absolute()));
    }

    #[test]
    fn knows_this_account_and_root_but_not_a_uid_nobody_has() {
        assert!(SystemProbe.has_account(SystemProbe.my_uid()));
        assert!(SystemProbe.has_account(0));
        assert!(!SystemProbe.has_account(424_242));
    }
}
