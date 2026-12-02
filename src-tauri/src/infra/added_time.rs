use std::ffi::CString;
use std::fs;
use std::mem::{MaybeUninit, size_of};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::UNIX_EPOCH;

/// What `getattrlist` writes for `ATTR_CMN_ADDEDTIME`: the length of what it returned, then the
/// time, packed on 4-byte boundaries.
#[repr(C, packed(4))]
struct AddedTime {
    length: u32,
    added: libc::timespec,
}

/// When `path` was put in its folder, the "Date Added" Finder shows, in milliseconds since the
/// Unix epoch. Unlike the modification time, it is new for a file just unzipped or moved in.
/// Falls back to the creation time where the volume doesn't record it. Links aren't followed.
pub fn date_added_ms(path: &Path) -> Option<i64> {
    recorded_date_added(path).or_else(|| creation_ms(path))
}

fn recorded_date_added(path: &Path) -> Option<i64> {
    let c_path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut request = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_ADDEDTIME,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    let mut buffer = MaybeUninit::<AddedTime>::zeroed();
    // SAFETY: `c_path` is NUL-terminated, `request` asks for one attribute, and `buffer` holds
    // as many bytes as the size passed for it.
    let status = unsafe {
        libc::getattrlist(
            c_path.as_ptr(),
            (&raw mut request).cast(),
            buffer.as_mut_ptr().cast(),
            size_of::<AddedTime>(),
            libc::FSOPT_NOFOLLOW,
        )
    };
    if status != 0 {
        return None;
    }
    // SAFETY: the buffer started zeroed, which is a valid `AddedTime`, and `getattrlist` only
    // wrote into it.
    let buffer = unsafe { buffer.assume_init() };
    // When the volume leaves the attribute out, only the length comes back.
    if (buffer.length as usize) < size_of::<AddedTime>() {
        return None;
    }
    let added = buffer.added;
    Some(added.tv_sec * 1000 + added.tv_nsec / 1_000_000)
}

fn creation_ms(path: &Path) -> Option<i64> {
    let created = fs::symlink_metadata(path).ok()?.created().ok()?;
    i64::try_from(created.duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::time::{Duration, SystemTime};

    use super::*;
    use crate::test_support::Fixture;

    fn now_ms() -> i64 {
        i64::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_millis(),
        )
        .expect("fits")
    }

    #[test]
    fn a_file_moved_in_was_added_now_even_if_it_was_modified_long_ago() {
        let fixture = Fixture::new();
        fixture.file("elsewhere/report.pdf", 1_000);
        let a_year_ago = SystemTime::now() - Duration::from_secs(365 * 24 * 60 * 60);
        File::options()
            .write(true)
            .open(fixture.path("elsewhere/report.pdf"))
            .and_then(|file| file.set_modified(a_year_ago))
            .expect("backdate");
        fixture.dir("Downloads");
        fs::rename(
            fixture.path("elsewhere/report.pdf"),
            fixture.path("Downloads/report.pdf"),
        )
        .expect("move in");

        let moved = fixture.path("Downloads/report.pdf");
        let added = date_added_ms(&moved).expect("date added");

        assert!((now_ms() - added).abs() < 60_000, "added {added}");
        assert_eq!(
            recorded_date_added(&moved),
            Some(added),
            "APFS records it for moves"
        );
    }

    #[test]
    fn a_missing_path_has_no_date() {
        let fixture = Fixture::new();

        assert_eq!(date_added_ms(&fixture.path("nope")), None);
    }
}
