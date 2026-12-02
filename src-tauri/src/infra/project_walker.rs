use std::fs;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::domain::{ArtifactRule, artifact_rule_for};

/// How deep below a project root to look; enough for monorepos like `apps/web/node_modules`.
const MAX_DEPTH: usize = 8;

/// Folders never worth descending into when looking for projects. Hidden folders such as
/// `.git` are skipped as well, unless a rule names them.
const SKIPPED_DIRS: &[&str] = &["node_modules"];

/// The build and dependency folders under `root`, each with the rule it matched. The search
/// doesn't follow symbolic links or go inside a folder it found.
pub fn find_artifacts(root: &Path) -> Vec<(PathBuf, &'static ArtifactRule)> {
    let mut found = Vec::new();
    let mut walker = WalkDir::new(root)
        .follow_links(false)
        .same_file_system(true)
        .max_depth(MAX_DEPTH)
        .into_iter();
    while let Some(entry) = walker.next() {
        let Ok(entry) = entry else {
            continue;
        };
        if entry.depth() == 0 || !entry.file_type().is_dir() {
            continue;
        }
        if let Some(rule) = artifact_rule_at(entry.path()) {
            found.push((entry.path().to_path_buf(), rule));
            walker.skip_current_dir();
            continue;
        }
        let name = entry.file_name().to_string_lossy();
        if name.starts_with('.') || SKIPPED_DIRS.contains(&name.as_ref()) {
            walker.skip_current_dir();
        }
    }
    found
}

/// The rule `path` satisfies: it must be a real folder (not a link) with a rule's name and
/// one of that rule's marker files next to it.
pub fn artifact_rule_at(path: &Path) -> Option<&'static ArtifactRule> {
    let rule = artifact_rule_for(path.file_name()?.to_str()?)?;
    let parent = path.parent()?;
    let is_dir = fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir());
    let has_marker = rule
        .markers
        .iter()
        .any(|marker| parent.join(marker).is_file());
    (is_dir && has_marker).then_some(rule)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::test_support::Fixture;

    fn found(fixture: &Fixture) -> Vec<String> {
        let mut paths: Vec<String> = find_artifacts(&fixture.path("Code"))
            .iter()
            .map(|(path, _)| fixture.relative(path.to_str().expect("utf-8")))
            .collect();
        paths.sort();
        paths
    }

    #[test]
    fn finds_folders_in_nested_workspaces() {
        let fixture = Fixture::new();
        fixture.file("Code/mono/package.json", 10);
        fixture.file("Code/mono/node_modules/x/index.js", 10);
        fixture.file("Code/mono/apps/web/package.json", 10);
        fixture.file("Code/mono/apps/web/.next/cache/a", 10);
        fixture.file("Code/mono/apps/web/node_modules/y/index.js", 10);

        assert_eq!(
            found(&fixture),
            [
                "Code/mono/apps/web/.next",
                "Code/mono/apps/web/node_modules",
                "Code/mono/node_modules",
            ]
        );
    }

    #[test]
    fn ignores_folders_without_their_marker() {
        let fixture = Fixture::new();
        fixture.file("Code/essay/build/chapter1.md", 10);
        fixture.file("Code/essay/target/notes.md", 10);
        fixture.file("Code/loose/node_modules/z/index.js", 10);

        assert!(found(&fixture).is_empty());
    }

    #[test]
    fn ignores_linked_folders() {
        let fixture = Fixture::new();
        fixture.file("Code/app/Cargo.toml", 10);
        fixture.file("elsewhere/build-output/bin", 10);
        symlink(
            fixture.path("elsewhere/build-output"),
            fixture.path("Code/app/target"),
        )
        .expect("symlink");

        assert!(found(&fixture).is_empty());
        assert_eq!(artifact_rule_at(&fixture.path("Code/app/target")), None);
    }

    #[test]
    fn skips_hidden_folders_such_as_git() {
        let fixture = Fixture::new();
        fixture.file("Code/app/.git/modules/package.json", 10);
        fixture.file("Code/app/.git/modules/node_modules/x/index.js", 10);

        assert!(found(&fixture).is_empty());
    }
}
