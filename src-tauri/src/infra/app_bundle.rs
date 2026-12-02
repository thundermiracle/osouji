use std::path::Path;

/// An app's identity, from its `Contents/Info.plist`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BundleInfo {
    pub id: String,
    /// `CFBundleName`, the name apps tend to give their folders in Application Support.
    pub name: String,
    pub version: Option<String>,
}

/// Reads an app's Info.plist, binary or XML. Without a bundle identifier it isn't an app
/// Osouji will touch.
pub fn read_bundle_info(app: &Path) -> Option<BundleInfo> {
    let value = plist::Value::from_file(app.join("Contents/Info.plist")).ok()?;
    let dictionary = value.as_dictionary()?;
    let text = |key: &str| {
        dictionary
            .get(key)
            .and_then(plist::Value::as_string)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let id = text("CFBundleIdentifier")?;
    let name = text("CFBundleName").or_else(|| Some(app.file_stem()?.to_str()?.to_owned()))?;
    Some(BundleInfo {
        id,
        name,
        version: text("CFBundleShortVersionString"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::Fixture;

    #[test]
    fn reads_an_xml_info_plist() {
        let fixture = Fixture::new();
        fixture.app("Applications/Foo.app", "com.example.foo", "Foo", 1_000);

        let info = read_bundle_info(&fixture.path("Applications/Foo.app")).expect("info");

        assert_eq!(info.id, "com.example.foo");
        assert_eq!(info.name, "Foo");
        assert_eq!(info.version.as_deref(), Some("1.0"));
    }

    #[test]
    fn reads_a_binary_info_plist() {
        let fixture = Fixture::new();
        fixture.dir("Applications/Bar.app/Contents");
        let mut dictionary = plist::Dictionary::new();
        dictionary.insert("CFBundleIdentifier".into(), "com.example.bar".into());
        plist::Value::Dictionary(dictionary)
            .to_file_binary(fixture.path("Applications/Bar.app/Contents/Info.plist"))
            .expect("write plist");

        let info = read_bundle_info(&fixture.path("Applications/Bar.app")).expect("info");

        assert_eq!(info.id, "com.example.bar");
        assert_eq!(info.name, "Bar", "falls back to the folder name");
    }

    #[test]
    fn ignores_folders_without_a_bundle_identifier() {
        let fixture = Fixture::new();
        fixture.file("Applications/Odd.app/Contents/Info.plist", 10);

        assert_eq!(
            read_bundle_info(&fixture.path("Applications/Odd.app")),
            None
        );
    }
}
