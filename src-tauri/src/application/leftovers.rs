use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::apps::AppProbe;
use super::cleaner::{Failure, FailureReason, Remover, remove, still_a_candidate};
use super::{RegisteredItem, ScanRoots, Tool, Tools};
use crate::domain::{CategoryId, CleanupItem, DeleteMode, ItemHint};
use crate::infra::listing;

/// What stands for Homebrew's old versions where other items have a path.
const HOMEBREW: &str = "brew:cleanup";
/// The folders Kiro CLI's updater leaves in the temporary folder, one per update: the disk
/// image it downloaded, often still mounted, and a copy of the app. Its `kiro-log` and
/// `kirorun` there are in use, and never match.
const KIRO_DOWNLOAD: &str = "kiro-cli-download";
const KIRO_TOOL: &str = "Kiro CLI（更新の残り）";
/// The on-device AI model each Chrome downloads into its folder in Application Support.
const CHROME_MODEL: &str = "OptGuideOnDeviceModel";
/// Each Chrome: its folder there, its app, and what the item is called.
const CHROMES: &[(&str, &str, &str)] = &[
    ("Chrome", "Google Chrome.app", "Chrome の AI モデル"),
    (
        "Chrome Beta",
        "Google Chrome Beta.app",
        "Chrome Beta の AI モデル",
    ),
    (
        "Chrome Dev",
        "Google Chrome Dev.app",
        "Chrome Dev の AI モデル",
    ),
    (
        "Chrome Canary",
        "Google Chrome Canary.app",
        "Chrome Canary の AI モデル",
    ),
];

/// How long brew may take to say what it would remove (it is slow to start), to remove it, and
/// hdiutil to detach a disk image.
const LOOK: Duration = Duration::from_secs(120);
const REMOVE: Duration = Duration::from_secs(30 * 60);
const DETACH: Duration = Duration::from_secs(60);

/// A leftover found on disk, before its size is known.
pub struct Leftover {
    pub path: PathBuf,
    pub tool: &'static str,
    pub hint: Option<ItemHint>,
}

/// The leftovers on disk: Kiro CLI's update folders, and each Chrome's AI model. Chrome
/// downloads its model again unless told not to, and while it runs, the model can't go.
pub fn find(roots: &ScanRoots, probe: &dyn AppProbe) -> Vec<Leftover> {
    let kiro = listing::visible_children(&roots.temp_dir)
        .unwrap_or_default()
        .into_iter()
        .filter(|path| is_kiro_download(path))
        .map(|path| Leftover {
            path,
            tool: KIRO_TOOL,
            hint: None,
        });
    let running = probe.running_executables().ok();
    let chrome = CHROMES.iter().filter_map(|(folder, app, tool)| {
        let path = roots.chrome_dir().join(folder).join(CHROME_MODEL);
        fs::symlink_metadata(&path).is_ok().then(|| Leftover {
            path,
            tool,
            hint: Some(if is_running(running.as_deref(), app) {
                ItemHint::OwnerRunning
            } else {
                ItemHint::Redownloads
            }),
        })
    });
    kiro.chain(chrome).collect()
}

/// Homebrew's old versions, as `brew cleanup --dry-run` lists them; none without Homebrew or
/// with nothing to remove. Plain `brew cleanup` keeps recent downloads, which the dev caches
/// list on their own.
pub fn homebrew_item(tools: &dyn Tools) -> Option<CleanupItem> {
    let output = tools
        .run(Tool::Brew, &["cleanup", "--dry-run"], LOOK)
        .ok()
        .filter(|output| output.success)?;
    let bytes = brew_size(&output.stdout, "would free approximately")?;
    (bytes > 0).then(|| CleanupItem {
        id: HOMEBREW.to_owned(),
        category: CategoryId::Leftovers,
        path: HOMEBREW.to_owned(),
        name: "brew cleanup".to_owned(),
        project: None,
        tool: Some("Homebrew（古いバージョン）".to_owned()),
        bundle_id: None,
        version: None,
        related: Vec::new(),
        related_bytes: 0,
        size_bytes: bytes,
        file_count: brew_file_count(&output.stdout),
        last_modified_ms: None,
        added_ms: None,
        last_used_ms: None,
        default_selected: CategoryId::Leftovers.preselects(None),
        removable: true,
        hint: None,
        command: Some("brew cleanup".to_owned()),
    })
}

/// Whether `path` is where `find` looks for a leftover.
pub fn is_leftover(roots: &ScanRoots, path: &Path) -> bool {
    let kiro = path.parent() == Some(roots.temp_dir.as_path())
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(KIRO_DOWNLOAD));
    kiro || chrome_app_for(roots, path).is_some()
}

/// Removes a leftover the scan listed and says how much that freed. Homebrew's old versions
/// go through `brew cleanup`, for good. A Kiro CLI update folder goes once its disk image is
/// detached; if that fails, nothing goes, as a deleted image that stays mounted frees nothing.
/// Chrome's model can't go while that Chrome runs.
pub fn clean(
    item: &RegisteredItem,
    mode: DeleteMode,
    roots: &ScanRoots,
    remover: &dyn Remover,
    probe: &dyn AppProbe,
    tools: &dyn Tools,
) -> Result<u64, Failure> {
    if item.path.as_os_str() == HOMEBREW {
        let output = tools
            .run(Tool::Brew, &["cleanup"], REMOVE)
            .map_err(|error| (FailureReason::Failed, Some(error.to_string())))?;
        if !output.success {
            return Err((FailureReason::Failed, Some(output.stderr.trim().to_owned())));
        }
        return Ok(brew_size(&output.stdout, "freed approximately").unwrap_or(item.size_bytes));
    }
    still_a_candidate(item, roots)?;
    if is_kiro_download(&item.path) {
        detach_images_in(&item.path, tools)?;
    } else if let Some(app) = chrome_app_for(roots, &item.path) {
        let running = probe
            .running_executables()
            .map_err(|error| (FailureReason::Failed, Some(error.to_string())))?;
        if is_running(Some(running.as_slice()), app) {
            return Err((FailureReason::Running, None));
        }
    }
    remove(remover, &item.path, mode)?;
    Ok(item.size_bytes)
}

fn is_kiro_download(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(KIRO_DOWNLOAD))
        && fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

/// The app whose AI model is at `path`, if that is where one is kept.
fn chrome_app_for(roots: &ScanRoots, path: &Path) -> Option<&'static str> {
    CHROMES
        .iter()
        .find(|(folder, ..)| roots.chrome_dir().join(folder).join(CHROME_MODEL) == path)
        .map(|(_, app, _)| *app)
}

/// Whether an app of this name runs, from wherever; when `ps` failed, it counts as running.
fn is_running(running: Option<&[PathBuf]>, app: &str) -> bool {
    running.is_none_or(|running| {
        running.iter().any(|executable| {
            executable
                .components()
                .any(|component| component.as_os_str() == app)
        })
    })
}

/// A disk image hdiutil has attached: its file, and the device of the whole disk.
#[derive(Debug, PartialEq, Eq)]
struct AttachedImage {
    file: PathBuf,
    device: String,
}

/// Detaches every disk image whose file lies in `folder`, and no other.
fn detach_images_in(folder: &Path, tools: &dyn Tools) -> Result<(), Failure> {
    let info = tools
        .run(Tool::Hdiutil, &["info", "-plist"], DETACH)
        .map_err(|error| (FailureReason::Failed, Some(error.to_string())))?;
    if !info.success {
        return Err((FailureReason::Failed, Some(info.stderr.trim().to_owned())));
    }
    // hdiutil may name the file through /private, where the folder came without it.
    let real_folder = fs::canonicalize(folder).ok();
    for image in attached_images(&info.stdout) {
        let inside = image.file.starts_with(folder)
            || real_folder.as_ref().is_some_and(|real_folder| {
                fs::canonicalize(&image.file).is_ok_and(|file| file.starts_with(real_folder))
            });
        if !inside {
            continue;
        }
        let detached = tools
            .run(Tool::Hdiutil, &["detach", &image.device], DETACH)
            .map_err(|error| (FailureReason::Failed, Some(error.to_string())))?;
        if !detached.success {
            // Typically "resource busy": something still reads from the mounted volume.
            return Err((
                FailureReason::InUse,
                Some(detached.stderr.trim().to_owned()),
            ));
        }
    }
    Ok(())
}

/// The images in `hdiutil info -plist`, each with the device of its whole disk, the shortest
/// of its entities (`/dev/disk4` before `/dev/disk4s1`).
fn attached_images(plist_xml: &str) -> Vec<AttachedImage> {
    let Ok(info) = plist::Value::from_reader_xml(plist_xml.as_bytes()) else {
        return Vec::new();
    };
    let images = info
        .as_dictionary()
        .and_then(|info| info.get("images"))
        .and_then(plist::Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    images
        .iter()
        .filter_map(|image| {
            let image = image.as_dictionary()?;
            let file = image.get("image-path")?.as_string()?;
            let device = image
                .get("system-entities")?
                .as_array()?
                .iter()
                .filter_map(|entity| entity.as_dictionary()?.get("dev-entry")?.as_string())
                .min_by_key(|device| device.len())?;
            Some(AttachedImage {
                file: PathBuf::from(file),
                device: device.to_owned(),
            })
        })
        .collect()
}

/// The size after `marker` in what brew prints, such as `would free approximately 34.6MB`.
/// brew counts in 1024s, whatever its units say.
fn brew_size(stdout: &str, marker: &str) -> Option<u64> {
    let line = stdout.lines().find(|line| line.contains(marker))?;
    let size = line.split(marker).nth(1)?.split_whitespace().next()?;
    let split = size
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(size.len());
    let (number, unit) = size.split_at(split);
    let number: f64 = number.parse().ok()?;
    let factor = match unit {
        "B" | "" => 1.0,
        "KB" => 1024.0,
        "MB" => 1024.0 * 1024.0,
        "GB" => 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some((number * factor).round() as u64)
}

/// How many files brew says it would remove: `Would remove: <path> (1,707 files, 34.6MB)`.
fn brew_file_count(stdout: &str) -> u64 {
    stdout
        .lines()
        .filter(|line| line.starts_with("Would remove:"))
        .map(|line| {
            line.rsplit_once(" (")
                .and_then(|(_, counts)| counts.split_once(" files"))
                .and_then(|(files, _)| files.replace(',', "").parse().ok())
                .unwrap_or(1)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{FakeProbe, FakeTools, Fixture, hdiutil_info};

    const DRY_RUN: &str = "Would remove: /opt/homebrew/Cellar/node/24.1.0 (2,402 files, 80.2MB)\n\
        Would remove: /opt/homebrew/Library/Homebrew/vendor/portable-ruby/4.0.9 (1,707 files, 34.6MB)\n\
        ==> This operation would free approximately 114.8MB of disk space.\n";

    #[test]
    fn finds_kiro_update_folders_and_chromes_model_only() {
        let fixture = Fixture::new();
        fixture.file("tmp/kiro-cli-downloadAB12CD/Kiro%20CLI.dmg", 9_000);
        fixture.file("tmp/kiro-log/kiro.log", 1_000);
        fixture.file("tmp/kirorun/socket", 1_000);
        fixture.file(
            "Library/Application Support/Google/Chrome/OptGuideOnDeviceModel/weights.bin",
            9_000,
        );
        fixture.file(
            "Library/Application Support/Google/Chrome/Default/Preferences",
            1_000,
        );

        let found = find(&fixture.roots(), &FakeProbe::mine());

        let paths: Vec<String> = found
            .iter()
            .map(|leftover| fixture.relative(leftover.path.to_str().expect("utf-8")))
            .collect();
        assert_eq!(
            paths,
            [
                "tmp/kiro-cli-downloadAB12CD",
                "Library/Application Support/Google/Chrome/OptGuideOnDeviceModel",
            ]
        );
        assert_eq!(found[0].hint, None);
        assert_eq!(found[1].hint, Some(ItemHint::Redownloads));
    }

    #[test]
    fn locks_chromes_model_while_that_chrome_runs() {
        let fixture = Fixture::new();
        fixture.file(
            "Library/Application Support/Google/Chrome/OptGuideOnDeviceModel/weights.bin",
            9_000,
        );
        fixture.file(
            "Library/Application Support/Google/Chrome Beta/OptGuideOnDeviceModel/weights.bin",
            9_000,
        );
        let chrome_running = FakeProbe {
            running: Some(vec![PathBuf::from(
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            )]),
            ..FakeProbe::mine()
        };

        let found = find(&fixture.roots(), &chrome_running);

        let hints: Vec<(&str, Option<ItemHint>)> = found
            .iter()
            .map(|leftover| (leftover.tool, leftover.hint))
            .collect();
        assert_eq!(
            hints,
            [
                ("Chrome の AI モデル", Some(ItemHint::OwnerRunning)),
                ("Chrome Beta の AI モデル", Some(ItemHint::Redownloads)),
            ]
        );
    }

    #[test]
    fn lists_homebrews_old_versions_unless_there_are_none() {
        let tools = FakeTools::default().answer("brew cleanup --dry-run", DRY_RUN);

        let item = homebrew_item(&tools).expect("item");

        assert_eq!(
            item.size_bytes,
            (114.8 * 1024.0 * 1024.0_f64).round() as u64
        );
        assert_eq!(item.file_count, 4_109);
        assert_eq!(item.command.as_deref(), Some("brew cleanup"));
        assert!(item.default_selected);
        assert!(homebrew_item(&FakeTools::default().answer("brew cleanup", "")).is_none());
        assert!(
            homebrew_item(&FakeTools::default()).is_none(),
            "no Homebrew"
        );
    }

    #[test]
    fn reads_each_attached_images_whole_disk() {
        let xml = hdiutil_info(&[
            (
                "/var/folders/xy/T/kiro-cli-downloadAB12CD/Kiro%20CLI.dmg",
                "/dev/disk4",
            ),
            ("/Users/me/Downloads/Other.dmg", "/dev/disk5"),
        ]);

        assert_eq!(
            attached_images(&xml),
            [
                AttachedImage {
                    file: PathBuf::from("/var/folders/xy/T/kiro-cli-downloadAB12CD/Kiro%20CLI.dmg"),
                    device: "/dev/disk4".to_owned(),
                },
                AttachedImage {
                    file: PathBuf::from("/Users/me/Downloads/Other.dmg"),
                    device: "/dev/disk5".to_owned(),
                },
            ]
        );
        assert!(attached_images("not a plist").is_empty());
    }
}
