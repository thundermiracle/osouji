use super::ItemHint;

const INSTALLER_EXTENSIONS: &[&str] = &["dmg", "iso", "mpkg", "pkg", "xip"];
const PARTIAL_EXTENSIONS: &[&str] = &["crdownload", "download", "opdownload", "part"];

/// What an entry in Downloads is, when its kind is worth pointing out.
pub fn download_hint(name: &str) -> Option<ItemHint> {
    let (_, extension) = name.rsplit_once('.')?;
    let extension = extension.to_ascii_lowercase();
    if INSTALLER_EXTENSIONS.contains(&extension.as_str()) {
        Some(ItemHint::Installer)
    } else if PARTIAL_EXTENSIONS.contains(&extension.as_str()) {
        Some(ItemHint::PartialDownload)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_installers_whatever_their_case() {
        assert_eq!(download_hint("Docker.dmg"), Some(ItemHint::Installer));
        assert_eq!(download_hint("Setup.PKG"), Some(ItemHint::Installer));
        assert_eq!(download_hint("Xcode_26.xip"), Some(ItemHint::Installer));
    }

    #[test]
    fn spots_unfinished_downloads() {
        assert_eq!(
            download_hint("video.mp4.crdownload"),
            Some(ItemHint::PartialDownload)
        );
        assert_eq!(
            download_hint("archive.zip.download"),
            Some(ItemHint::PartialDownload)
        );
    }

    #[test]
    fn says_nothing_about_other_files() {
        for name in ["report.pdf", "photos.zip", "README", "dmg"] {
            assert_eq!(download_hint(name), None, "{name}");
        }
    }
}
