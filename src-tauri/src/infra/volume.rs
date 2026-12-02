use std::ffi::CString;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskSpace {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

/// The size and free space of the volume holding `path`, as `df` reports them; space macOS
/// could purge on demand isn't counted as free.
pub fn disk_space(path: &Path) -> Option<DiskSpace> {
    let c_path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats = MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `c_path` is a NUL-terminated string and `stats` has room for a `statfs`.
    if unsafe { libc::statfs(c_path.as_ptr(), stats.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: `statfs` returned 0, so it filled in `stats`.
    let stats = unsafe { stats.assume_init() };
    let block_size = u64::from(stats.f_bsize);
    Some(DiskSpace {
        total_bytes: stats.f_blocks * block_size,
        available_bytes: stats.f_bavail * block_size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_the_volume_of_an_existing_path() {
        let space = disk_space(Path::new("/")).expect("statfs");
        assert!(space.total_bytes > 0);
        assert!(space.available_bytes <= space.total_bytes);
    }

    #[test]
    fn reports_nothing_for_a_missing_path() {
        assert_eq!(disk_space(Path::new("/definitely/not/here")), None);
    }
}
