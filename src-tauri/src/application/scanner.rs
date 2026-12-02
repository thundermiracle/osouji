use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde::Serialize;

use super::apps::{self, AppProbe};
use super::{ScanRoots, Tools, dev_caches, docker, leftovers};
use crate::domain::{CategoryId, CleanupItem, ItemHint, cache_hint, download_hint, library_cache};
use crate::infra::processes::SystemProbe;
use crate::infra::{added_time, disk_usage, listing, project_walker, spotlight};

/// Why a category came back empty or incomplete.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanIssue {
    /// None of the folders this category looks in exist.
    RootMissing,
    /// macOS wouldn't let Osouji list a folder this category looks in.
    PermissionDenied,
    /// The tool this category asks, such as Docker, isn't installed.
    ToolMissing,
    /// The tool is installed but doesn't answer, like Docker after Docker Desktop quit.
    NotRunning,
    /// The tool answered, but with an error, or not in time.
    ToolFailed,
    /// The user hasn't chosen where to look yet, as with the project folders.
    NotConfigured,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryScan {
    pub category: CategoryId,
    /// The folders that were searched, among those that exist.
    pub roots: Vec<String>,
    pub items: Vec<CleanupItem>,
    pub issue: Option<ScanIssue>,
}

/// A path a category's rule picked, before its size is known.
struct Candidate {
    path: PathBuf,
    project: Option<PathBuf>,
    tool: Option<&'static str>,
    hint: Option<ItemHint>,
    app: Option<AppDetails>,
}

/// What an app candidate carries besides its bundle.
struct AppDetails {
    bundle_id: String,
    version: Option<String>,
    related: Vec<PathBuf>,
    last_used_ms: Option<i64>,
}

/// Finds what `category` could clean and measures each item, largest first. Items that take
/// no space, or whose paths aren't valid UTF-8, are left out. `tools` answers for what only a
/// tool knows about, such as Docker's images.
pub fn scan(category: CategoryId, roots: &ScanRoots, tools: &dyn Tools) -> CategoryScan {
    scan_with(category, roots, &SystemProbe, tools)
}

/// `scan`, asking `probe` which processes run and who this is.
pub fn scan_with(
    category: CategoryId,
    roots: &ScanRoots,
    probe: &dyn AppProbe,
    tools: &dyn Tools,
) -> CategoryScan {
    let (candidates, issue) = match category {
        // Dev tools' folders in Caches are listed with the dev caches instead.
        CategoryId::AppCaches => entries_in(
            &roots.caches_dir(),
            roots,
            |name| library_cache(name).is_none(),
            cache_hint,
        ),
        CategoryId::DevCaches => (dev_cache_candidates(roots), None),
        CategoryId::Logs => entries_in(&roots.logs_dir(), roots, |_| true, |_| None),
        CategoryId::ProjectArtifacts => project_artifacts(&roots.project_roots),
        CategoryId::Downloads => entries_in(&roots.downloads_dir(), roots, |_| true, download_hint),
        CategoryId::Applications => (app_candidates(roots, probe), None),
        // Docker's items aren't files; docker says what each takes.
        CategoryId::Docker => {
            let (items, issue) = docker::scan(tools);
            return finish(category, roots, items, issue);
        }
        // Folders, measured like the rest, and Homebrew's old versions, which brew measures.
        CategoryId::Leftovers => {
            let mut items = measure_all(category, leftover_candidates(roots, probe));
            items.extend(leftovers::homebrew_item(tools));
            return finish(category, roots, items, None);
        }
    };
    let items = measure_all(category, candidates);
    finish(category, roots, items, issue)
}

fn measure_all(category: CategoryId, candidates: Vec<Candidate>) -> Vec<CleanupItem> {
    candidates
        .into_par_iter()
        .filter_map(|candidate| measure(category, candidate))
        .collect()
}

/// The scan's result, its items largest first.
fn finish(
    category: CategoryId,
    roots: &ScanRoots,
    mut items: Vec<CleanupItem>,
    issue: Option<ScanIssue>,
) -> CategoryScan {
    items.sort_by(|a, b| {
        b.size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.path.cmp(&b.path))
    });
    CategoryScan {
        category,
        roots: roots
            .roots_for(category)
            .iter()
            .filter(|root| root.exists())
            .filter_map(|root| root.to_str().map(str::to_owned))
            .collect(),
        items,
        issue,
    }
}

fn entries_in(
    dir: &Path,
    roots: &ScanRoots,
    keep: fn(&str) -> bool,
    hint_for: fn(&str) -> Option<ItemHint>,
) -> (Vec<Candidate>, Option<ScanIssue>) {
    let children = match listing::visible_children(dir) {
        Ok(children) => children,
        Err(error) => return (Vec::new(), Some(issue_for(&error))),
    };
    let candidates = children
        .into_iter()
        .filter_map(|path| {
            let name = path.file_name()?.to_str()?;
            if roots.is_own(name) || !keep(name) {
                return None;
            }
            let hint = hint_for(name);
            Some(Candidate {
                path,
                project: None,
                tool: None,
                hint,
                app: None,
            })
        })
        .collect();
    (candidates, None)
}

fn dev_cache_candidates(roots: &ScanRoots) -> Vec<Candidate> {
    dev_caches::find(roots)
        .into_iter()
        .map(|cache| Candidate {
            path: cache.path,
            project: None,
            tool: cache.tool,
            hint: cache.hint,
            app: None,
        })
        .collect()
}

fn app_candidates(roots: &ScanRoots, probe: &dyn AppProbe) -> Vec<Candidate> {
    let found = apps::find(roots, probe);
    let paths: Vec<&Path> = found.iter().map(|app| app.path.as_path()).collect();
    // One mdls run for every app; asking app by app would take a process each.
    let last_used = spotlight::last_used_ms(&paths);
    found
        .into_iter()
        .zip(last_used)
        .map(|(app, last_used_ms)| Candidate {
            path: app.path,
            project: None,
            tool: None,
            hint: app.block,
            app: Some(AppDetails {
                bundle_id: app.info.id,
                version: app.info.version,
                related: app.related,
                last_used_ms,
            }),
        })
        .collect()
}

fn leftover_candidates(roots: &ScanRoots, probe: &dyn AppProbe) -> Vec<Candidate> {
    leftovers::find(roots, probe)
        .into_iter()
        .map(|leftover| Candidate {
            path: leftover.path,
            project: None,
            tool: Some(leftover.tool),
            hint: leftover.hint,
            app: None,
        })
        .collect()
}

fn project_artifacts(project_roots: &[PathBuf]) -> (Vec<Candidate>, Option<ScanIssue>) {
    if project_roots.is_empty() {
        return (Vec::new(), Some(ScanIssue::NotConfigured));
    }
    let existing: Vec<&PathBuf> = project_roots.iter().filter(|root| root.is_dir()).collect();
    if existing.is_empty() {
        return (Vec::new(), Some(ScanIssue::RootMissing));
    }
    // What a folder chosen inside another holds is listed once.
    let mut seen = HashSet::new();
    let candidates = existing
        .into_iter()
        .flat_map(|root| project_walker::find_artifacts(root))
        .filter(|(path, _)| seen.insert(path.clone()))
        .map(|(path, rule)| Candidate {
            project: path.parent().map(Path::to_path_buf),
            path,
            tool: None,
            hint: rule.hint,
            app: None,
        })
        .collect();
    (candidates, None)
}

fn issue_for(error: &io::Error) -> ScanIssue {
    match error.kind() {
        io::ErrorKind::PermissionDenied => ScanIssue::PermissionDenied,
        _ => ScanIssue::RootMissing,
    }
}

fn measure(category: CategoryId, candidate: Candidate) -> Option<CleanupItem> {
    let path = candidate.path.to_str()?.to_owned();
    let name = candidate.path.file_name()?.to_str()?.to_owned();
    let project = match &candidate.project {
        Some(project) => Some(project.to_str()?.to_owned()),
        None => None,
    };
    let usage = disk_usage::measure(&candidate.path);
    if usage.bytes == 0 {
        return None;
    }
    let added_ms = match category {
        CategoryId::Downloads => added_time::date_added_ms(&candidate.path),
        _ => None,
    };
    // Running apps, other people's apps and the like can't be removed; the hint says which.
    let removable = !candidate.hint.is_some_and(ItemHint::blocks_removal);
    let (bundle_id, version, related, related_bytes, last_used_ms) = match candidate.app {
        Some(app) => {
            let related: Vec<String> = app
                .related
                .iter()
                .filter_map(|path| path.to_str().map(str::to_owned))
                .collect();
            let related_bytes = related
                .iter()
                .map(|path| disk_usage::measure(Path::new(path)).bytes)
                .sum();
            (
                Some(app.bundle_id),
                app.version,
                related,
                related_bytes,
                app.last_used_ms,
            )
        }
        None => (None, None, Vec::new(), 0, None),
    };
    Some(CleanupItem {
        id: path.clone(),
        category,
        path,
        name,
        project,
        tool: candidate.tool.map(str::to_owned),
        bundle_id,
        version,
        related,
        related_bytes,
        size_bytes: usage.bytes,
        file_count: usage.files,
        last_modified_ms: usage.newest_modified_ms,
        added_ms,
        last_used_ms,
        default_selected: category.preselects(candidate.hint),
        removable,
        hint: candidate.hint,
        command: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{FakeProbe, FakeTools, Fixture, item_named};

    /// Scans with no tools installed; the categories made of files need none.
    fn scan(category: CategoryId, roots: &ScanRoots) -> CategoryScan {
        super::scan(category, roots, &FakeTools::default())
    }

    fn by_relative_path(fixture: &Fixture, scan: &CategoryScan) -> Vec<String> {
        let mut paths: Vec<String> = scan
            .items
            .iter()
            .map(|item| fixture.relative(&item.path))
            .collect();
        paths.sort();
        paths
    }

    #[test]
    fn lists_app_caches_with_apple_ones_unchecked() {
        let fixture = Fixture::new();
        fixture.file("Library/Caches/com.google.Chrome/Cache/data", 20_000);
        fixture.file("Library/Caches/com.apple.Safari/cache.db", 8_000);
        fixture.file("Library/Caches/AAProfilePicture_1.png", 5_000);

        let scan = scan(CategoryId::AppCaches, &fixture.roots());

        assert_eq!(scan.issue, None);
        assert_eq!(scan.items.len(), 3);
        let chrome = item_named(&scan, "com.google.Chrome");
        assert!(chrome.default_selected);
        assert!(chrome.size_bytes >= 20_000);
        assert_eq!(chrome.file_count, 1);
        assert!(chrome.last_modified_ms.is_some());
        let safari = item_named(&scan, "com.apple.Safari");
        assert!(!safari.default_selected);
        assert_eq!(safari.hint, Some(ItemHint::AppleService));
        assert!(!item_named(&scan, "AAProfilePicture_1.png").default_selected);
        assert_eq!(scan.items[0].name, "com.google.Chrome", "largest first");
    }

    #[test]
    fn leaves_out_hidden_empty_and_own_entries() {
        let fixture = Fixture::new();
        fixture.file("Library/Caches/com.example.app/data", 4_000);
        fixture.file("Library/Caches/.hidden/data", 4_000);
        fixture.dir("Library/Caches/empty");
        fixture.file("Library/Caches/com.example.osouji/WebKit/data", 4_000);
        fixture.file("Library/Logs/com.example.osouji/app.log", 4_000);

        let caches = scan(CategoryId::AppCaches, &fixture.roots());
        let names: Vec<&str> = caches.items.iter().map(|item| item.name.as_str()).collect();
        assert_eq!(names, ["com.example.app"]);
        assert!(scan(CategoryId::Logs, &fixture.roots()).items.is_empty());
    }

    #[test]
    fn lists_dev_tool_caches_wherever_they_live() {
        let fixture = Fixture::new();
        fixture.file(".npm/_cacache/content-v2/sha512/ab", 9_000);
        fixture.file("Library/pnpm/store/v10/files/00/ab", 9_000);
        fixture.file(".cargo/registry/cache/index.crates.io/serde.crate", 9_000);
        fixture.file(".cargo/bin/cargo", 9_000);
        fixture.file("go/pkg/mod/example.com/lib@v1.0.0/lib.go", 9_000);
        fixture.file("Library/Caches/Homebrew/downloads/wget.tar.gz", 9_000);
        fixture.file("Library/Caches/ms-playwright/chromium/chrome", 9_000);
        fixture.file("Library/Caches/com.google.Chrome/Cache/data", 9_000);
        fixture.file(".cache/uv/archive-v0/x", 9_000);
        fixture.file(".cache/huggingface/hub/model.safetensors", 9_000);
        fixture.file(".cache/mystery-tool/state", 9_000);

        let dev = scan(CategoryId::DevCaches, &fixture.roots());

        assert_eq!(
            by_relative_path(&fixture, &dev),
            [
                ".cache/huggingface",
                ".cache/mystery-tool",
                ".cache/uv",
                ".cargo/registry",
                ".npm/_cacache",
                "Library/Caches/Homebrew",
                "Library/Caches/ms-playwright",
                "Library/pnpm/store",
                "go/pkg/mod",
            ]
        );
        let homebrew = item_named(&dev, "Homebrew");
        assert_eq!(homebrew.tool.as_deref(), Some("Homebrew"));
        assert!(homebrew.default_selected);
        assert!(item_named(&dev, "_cacache").default_selected);
        assert!(item_named(&dev, "uv").default_selected);
        for (name, hint) in [
            ("mod", ItemHint::ReadOnlyFiles),
            ("ms-playwright", ItemHint::KeepsState),
            ("huggingface", ItemHint::LargeDownloads),
            ("mystery-tool", ItemHint::UnknownTool),
        ] {
            let item = item_named(&dev, name);
            assert_eq!(item.hint, Some(hint), "{name}");
            assert!(!item.default_selected, "{name}");
        }
        assert_eq!(item_named(&dev, "mystery-tool").tool, None);

        let app = scan(CategoryId::AppCaches, &fixture.roots());
        let app_names: Vec<&str> = app.items.iter().map(|item| item.name.as_str()).collect();
        assert_eq!(
            app_names,
            ["com.google.Chrome"],
            "dev tools aren't listed twice"
        );
    }

    #[test]
    fn lists_downloads_unchecked_with_their_kind_and_date_added() {
        let fixture = Fixture::new();
        fixture.file("Downloads/Docker.dmg", 9_000);
        fixture.file("Downloads/video.mp4.crdownload", 9_000);
        fixture.file("Downloads/report.pdf", 9_000);
        fixture.file("Downloads/.DS_Store", 9_000);

        let scan = scan(CategoryId::Downloads, &fixture.roots());

        assert_eq!(
            by_relative_path(&fixture, &scan),
            [
                "Downloads/Docker.dmg",
                "Downloads/report.pdf",
                "Downloads/video.mp4.crdownload",
            ]
        );
        assert!(scan.items.iter().all(|item| !item.default_selected));
        assert!(scan.items.iter().all(|item| item.added_ms.is_some()));
        assert_eq!(
            item_named(&scan, "Docker.dmg").hint,
            Some(ItemHint::Installer)
        );
        assert_eq!(
            item_named(&scan, "video.mp4.crdownload").hint,
            Some(ItemHint::PartialDownload)
        );
        assert_eq!(item_named(&scan, "report.pdf").hint, None);
    }

    #[test]
    fn preselects_logs() {
        let fixture = Fixture::new();
        fixture.file("Library/Logs/DiagnosticReports/crash.ips", 6_000);

        let scan = scan(CategoryId::Logs, &fixture.roots());

        assert_eq!(scan.items.len(), 1);
        assert!(scan.items[0].default_selected);
    }

    #[test]
    fn reports_a_missing_folder() {
        let fixture = Fixture::new();

        let scan = scan(CategoryId::AppCaches, &fixture.roots());

        assert!(scan.items.is_empty());
        assert_eq!(scan.issue, Some(ScanIssue::RootMissing));
        assert!(scan.roots.is_empty(), "only folders that exist are shown");
    }

    #[test]
    fn finds_project_artifacts_only_next_to_their_marker() {
        let fixture = Fixture::new();
        fixture.file("Code/web/package.json", 100);
        fixture.file("Code/web/node_modules/react/index.js", 9_000);
        fixture.file("Code/web/node_modules/a/node_modules/b/index.js", 9_000);
        fixture.file("Code/tool/Cargo.toml", 100);
        fixture.file("Code/tool/target/debug/tool", 30_000);
        fixture.file("Code/notes/target/my-own-work.md", 5_000);
        fixture.file("Code/ml/pyproject.toml", 100);
        fixture.file("Code/ml/.venv/lib/site.py", 5_000);
        fixture.file("Code/.hidden/package.json", 100);
        fixture.file("Code/.hidden/node_modules/x/index.js", 5_000);

        let scan = scan(CategoryId::ProjectArtifacts, &fixture.roots());

        assert_eq!(
            by_relative_path(&fixture, &scan),
            ["Code/ml/.venv", "Code/tool/target", "Code/web/node_modules"]
        );
        assert!(scan.items.iter().all(|item| !item.default_selected));
        let web = scan
            .items
            .iter()
            .find(|item| item.name == "node_modules")
            .expect("node_modules");
        assert_eq!(
            web.project.as_deref().map(|p| fixture.relative(p)),
            Some("Code/web".to_owned())
        );
        assert!(web.size_bytes >= 18_000, "nested modules count toward it");
        assert_eq!(item_named(&scan, ".venv").hint, Some(ItemHint::VirtualEnv));
    }

    #[test]
    fn reports_missing_project_roots() {
        let fixture = Fixture::new();

        let scan = scan(CategoryId::ProjectArtifacts, &fixture.roots());

        assert_eq!(scan.issue, Some(ScanIssue::RootMissing));
    }

    #[test]
    fn waits_for_project_folders_to_be_chosen() {
        let fixture = Fixture::new();
        fixture.file("Code/web/package.json", 100);
        fixture.file("Code/web/node_modules/react/index.js", 9_000);
        let roots = ScanRoots {
            project_roots: Vec::new(),
            ..fixture.roots()
        };

        let scan = scan(CategoryId::ProjectArtifacts, &roots);

        assert_eq!(scan.issue, Some(ScanIssue::NotConfigured));
        assert!(scan.items.is_empty());
    }

    #[test]
    fn lists_once_what_a_folder_chosen_inside_another_holds() {
        let fixture = Fixture::new();
        fixture.file("Code/web/package.json", 100);
        fixture.file("Code/web/node_modules/react/index.js", 9_000);
        let roots = ScanRoots {
            project_roots: vec![fixture.path("Code"), fixture.path("Code/web")],
            ..fixture.roots()
        };

        let scan = scan(CategoryId::ProjectArtifacts, &roots);

        assert_eq!(by_relative_path(&fixture, &scan), ["Code/web/node_modules"]);
    }

    #[test]
    fn lists_apps_unchecked_with_their_leftovers_beside_them() {
        let fixture = Fixture::new();
        fixture.app("Applications/Foo.app", "com.example.foo", "Foo", 20_000);
        fixture.file("Library/Application Support/Foo/data.db", 8_000);
        fixture.file("Library/Caches/com.example.foo/cache", 4_000);
        fixture.app("Applications/Busy.app", "com.example.busy", "Busy", 9_000);
        let probe = FakeProbe {
            running: Some(vec![
                fixture.path("Applications/Busy.app/Contents/MacOS/Busy"),
            ]),
            ..FakeProbe::mine()
        };

        let scan = scan_with(
            CategoryId::Applications,
            &fixture.roots(),
            &probe,
            &FakeTools::default(),
        );

        let foo = item_named(&scan, "Foo.app");
        assert_eq!(foo.bundle_id.as_deref(), Some("com.example.foo"));
        assert_eq!(foo.version.as_deref(), Some("1.0"));
        assert_eq!(foo.related.len(), 2);
        assert!(foo.related_bytes >= 12_000);
        assert!(foo.size_bytes >= 20_000, "the bundle only, leftovers apart");
        assert!(foo.removable);
        assert!(!foo.default_selected);
        let busy = item_named(&scan, "Busy.app");
        assert!(!busy.removable);
        assert_eq!(busy.hint, Some(ItemHint::AppRunning));
    }

    #[test]
    fn lets_apps_root_owns_be_checked_saying_they_need_an_administrator() {
        let fixture = Fixture::new();
        fixture.app(
            "Applications/Store.app",
            "com.example.store",
            "Store",
            9_000,
        );
        let probe = FakeProbe {
            root_owned: vec![fixture.path("Applications/Store.app")],
            ..FakeProbe::mine()
        };

        let scan = scan_with(
            CategoryId::Applications,
            &fixture.roots(),
            &probe,
            &FakeTools::default(),
        );

        let store = item_named(&scan, "Store.app");
        assert_eq!(store.hint, Some(ItemHint::AppNeedsAdmin));
        assert!(store.removable);
        assert!(!store.default_selected);
    }

    #[test]
    fn lists_leftovers_with_chromes_model_unchecked() {
        let fixture = Fixture::new();
        fixture.file("tmp/kiro-cli-downloadAB12CD/Kiro%20CLI.dmg", 20_000);
        fixture.file("tmp/kiro-log/kiro.log", 1_000);
        fixture.file(
            "Library/Application Support/Google/Chrome/OptGuideOnDeviceModel/weights.bin",
            9_000,
        );
        let tools = FakeTools::default().answer(
            "brew cleanup --dry-run",
            "Would remove: /opt/homebrew/Cellar/node/24.1.0 (2,402 files, 80.2MB)\n\
             ==> This operation would free approximately 80.2MB of disk space.\n",
        );

        let scan = scan_with(
            CategoryId::Leftovers,
            &fixture.roots(),
            &FakeProbe::mine(),
            &tools,
        );

        let names: Vec<&str> = scan.items.iter().map(|item| item.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "brew cleanup",
                "kiro-cli-downloadAB12CD",
                "OptGuideOnDeviceModel"
            ]
        );
        let kiro = item_named(&scan, "kiro-cli-downloadAB12CD");
        assert!(kiro.default_selected);
        assert_eq!(kiro.tool.as_deref(), Some("Kiro CLI（更新の残り）"));
        let model = item_named(&scan, "OptGuideOnDeviceModel");
        assert!(!model.default_selected);
        assert!(model.removable);
        assert_eq!(model.hint, Some(ItemHint::Redownloads));
        let brew = item_named(&scan, "brew cleanup");
        assert!(brew.default_selected);
        assert_eq!(brew.command.as_deref(), Some("brew cleanup"));
    }

    /// Scans this Mac's real home folder and prints what it found, removing nothing:
    /// `cargo test --release -- --ignored --nocapture scans_this_mac`. Downloads is left out:
    /// reading it from a terminal makes macOS ask that terminal for access.
    #[test]
    #[ignore = "reads the real home folder"]
    fn scans_this_mac() {
        let environment = crate::infra::environment::resolve("com.thundermiracle.osouji");
        let tools = crate::infra::tools::SystemTools::new(&environment.roots.home, false);
        for category in [
            CategoryId::AppCaches,
            CategoryId::DevCaches,
            CategoryId::Logs,
            CategoryId::ProjectArtifacts,
            CategoryId::Applications,
            CategoryId::Docker,
            CategoryId::Leftovers,
        ] {
            let started = std::time::Instant::now();
            let scan = super::scan(category, &environment.roots, &tools);
            let total: u64 = scan.items.iter().map(|item| item.size_bytes).sum();
            let preselected: u64 = scan
                .items
                .iter()
                .filter(|item| item.default_selected)
                .map(|item| item.size_bytes)
                .sum();
            println!(
                "{category:?}: {} items, {} MB, {} MB preselected, {:?}, issue {:?}",
                scan.items.len(),
                total / 1_000_000,
                preselected / 1_000_000,
                started.elapsed(),
                scan.issue
            );
            for item in scan.items.iter().take(8) {
                println!(
                    "  {:>7} MB  {}{}{}",
                    item.size_bytes / 1_000_000,
                    item.path,
                    item.hint
                        .map(|hint| format!("  [{hint:?}]"))
                        .unwrap_or_default(),
                    if item.default_selected {
                        "  [preselected]"
                    } else {
                        ""
                    }
                );
            }
        }
    }
}
