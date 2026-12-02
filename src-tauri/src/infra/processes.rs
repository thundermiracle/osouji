use std::io;
use std::path::PathBuf;
use std::process::Command;

use crate::application::AppProbe;

/// The real system: this process's uid, and what `ps` says is running for every account.
pub struct SystemProbe;

impl AppProbe for SystemProbe {
    fn my_uid(&self) -> u32 {
        // SAFETY: getuid takes nothing and cannot fail.
        unsafe { libc::getuid() }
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
}
