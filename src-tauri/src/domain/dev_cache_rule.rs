use super::ItemHint;

/// A cache a dev tool keeps at a fixed place in the home folder; the whole folder goes.
#[derive(Debug, PartialEq, Eq)]
pub struct DevCacheRule {
    /// Where it is, relative to the home folder.
    pub path: &'static str,
    pub tool: &'static str,
    pub hint: Option<ItemHint>,
}

/// A dev tool's cache folder, known by its name inside `~/Library/Caches` or `~/.cache`.
#[derive(Debug, PartialEq, Eq)]
pub struct NamedCache {
    pub name: &'static str,
    pub tool: &'static str,
    pub hint: Option<ItemHint>,
}

const fn fixed(path: &'static str, tool: &'static str, hint: Option<ItemHint>) -> DevCacheRule {
    DevCacheRule { path, tool, hint }
}

const fn named(name: &'static str, tool: &'static str, hint: Option<ItemHint>) -> NamedCache {
    NamedCache { name, tool, hint }
}

pub const FIXED_DEV_CACHES: &[DevCacheRule] = &[
    fixed(".npm/_cacache", "npm", None),
    fixed(".npm/_npx", "npx", None),
    fixed(".npm/_logs", "npm（ログ）", None),
    fixed("Library/pnpm/store", "pnpm（ストア）", None),
    fixed(".yarn/berry/cache", "Yarn", None),
    fixed(".bun/install/cache", "Bun", None),
    fixed(".cargo/registry", "Cargo（レジストリ）", None),
    fixed(".cargo/git", "Cargo（git）", None),
    fixed(".gradle/caches", "Gradle", None),
    fixed(".gradle/wrapper/dists", "Gradle Wrapper", None),
    fixed(".composer/cache", "Composer", None),
    fixed(".m2/repository", "Maven", Some(ItemHint::MayHoldLocalWork)),
    fixed(
        ".cocoapods/repos",
        "CocoaPods（スペック）",
        Some(ItemHint::MayHoldLocalWork),
    ),
    fixed(
        "go/pkg/mod",
        "Go（モジュール）",
        Some(ItemHint::ReadOnlyFiles),
    ),
];

/// Dev tools' folders in `~/Library/Caches`, listed with the dev caches rather than the app caches.
const LIBRARY_CACHES: &[NamedCache] = &[
    named("Homebrew", "Homebrew", None),
    named("pip", "pip", None),
    named("pip-audit", "pip-audit", None),
    named("pypoetry", "Poetry", None),
    named("pnpm", "pnpm（メタデータ）", None),
    named("Yarn", "Yarn", None),
    named("typescript", "TypeScript", None),
    named("go-build", "Go（ビルド）", None),
    named("golangci-lint", "golangci-lint", None),
    named("CocoaPods", "CocoaPods", None),
    named("deno", "Deno", None),
    named("bun", "Bun", None),
    named("node-gyp", "node-gyp", None),
    named("prisma-nodejs", "Prisma", None),
    named("dev.biomejs.biome", "Biome", None),
    named("Cypress", "Cypress", None),
    named("electron", "Electron", None),
    named("electron-builder", "electron-builder", None),
    named("org.swift.swiftpm", "Swift Package Manager", None),
    named("copier", "Copier", None),
    // Playwright's browsers, and the profiles its MCP server signs in with.
    named("ms-playwright", "Playwright", Some(ItemHint::KeepsState)),
];

/// Folders in `~/.cache` known to hold only downloads or build output, and a few that deserve a
/// look first. Anything else there is listed unchecked as an unknown tool's.
const XDG_CACHES: &[NamedCache] = &[
    named("uv", "uv", None),
    named("pip", "pip", None),
    named("pre-commit", "pre-commit", None),
    named("pypoetry", "Poetry", None),
    named("ruff", "Ruff", None),
    named("black", "Black", None),
    named("puppeteer", "Puppeteer", None),
    named("prisma", "Prisma", None),
    named("ncc", "ncc", None),
    named("node", "Node.js（corepack など）", None),
    named("node-gyp", "node-gyp", None),
    named("typescript", "TypeScript", None),
    named("yarn", "Yarn", None),
    named("pnpm", "pnpm", None),
    named("deno", "Deno", None),
    named("bun", "Bun", None),
    named("go-build", "Go（ビルド）", None),
    named("golangci-lint", "golangci-lint", None),
    named("gh", "GitHub CLI", None),
    named("electron", "Electron", None),
    named("electron-builder", "electron-builder", None),
    named("Cypress", "Cypress", None),
    named("ms-playwright", "Playwright", Some(ItemHint::KeepsState)),
    named(
        "chrome-devtools-mcp",
        "Chrome DevTools MCP",
        Some(ItemHint::KeepsState),
    ),
    named(
        "huggingface",
        "Hugging Face",
        Some(ItemHint::LargeDownloads),
    ),
];

/// The dev tool that keeps `~/Library/Caches/<name>`, if one does.
pub fn library_cache(name: &str) -> Option<&'static NamedCache> {
    LIBRARY_CACHES.iter().find(|cache| cache.name == name)
}

/// Who keeps `~/.cache/<name>` and what to know about it; unknown folders get no tool and the
/// `UnknownTool` hint.
pub fn xdg_cache(name: &str) -> (Option<&'static str>, Option<ItemHint>) {
    match XDG_CACHES.iter().find(|cache| cache.name == name) {
        Some(cache) => (Some(cache.tool), cache.hint),
        None => (None, Some(ItemHint::UnknownTool)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_caches_are_relative_and_deeper_than_the_home_folder() {
        for rule in FIXED_DEV_CACHES {
            assert!(!rule.path.starts_with('/'), "{}", rule.path);
            assert!(
                rule.path.contains('/'),
                "{} would be a whole tool folder",
                rule.path
            );
        }
    }

    #[test]
    fn knows_dev_tools_in_library_caches() {
        assert_eq!(
            library_cache("Homebrew").map(|cache| cache.tool),
            Some("Homebrew")
        );
        assert_eq!(
            library_cache("ms-playwright").and_then(|cache| cache.hint),
            Some(ItemHint::KeepsState)
        );
        assert_eq!(library_cache("com.google.Chrome"), None);
    }

    #[test]
    fn leaves_unknown_xdg_caches_unchecked() {
        assert_eq!(xdg_cache("uv"), (Some("uv"), None));
        assert_eq!(
            xdg_cache("huggingface"),
            (Some("Hugging Face"), Some(ItemHint::LargeDownloads))
        );
        assert_eq!(xdg_cache("claude"), (None, Some(ItemHint::UnknownTool)));
    }
}
