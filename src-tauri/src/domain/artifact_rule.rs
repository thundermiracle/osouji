use super::ItemHint;

/// A folder inside a project that a tool can regenerate, known by its name and a file next to it.
#[derive(Debug, PartialEq, Eq)]
pub struct ArtifactRule {
    pub dir_name: &'static str,
    /// The folder counts only when its parent holds one of these files: a bare `target` or
    /// `build` folder can be someone's own work.
    pub markers: &'static [&'static str],
    pub hint: Option<ItemHint>,
}

const NODE: &[&str] = &["package.json"];
const GRADLE: &[&str] = &[
    "build.gradle",
    "build.gradle.kts",
    "settings.gradle",
    "settings.gradle.kts",
];
const GRADLE_OR_FLUTTER: &[&str] = &[
    "build.gradle",
    "build.gradle.kts",
    "settings.gradle",
    "settings.gradle.kts",
    "pubspec.yaml",
];
const PYTHON: &[&str] = &["pyproject.toml", "requirements.txt", "setup.py", "Pipfile"];

const RULES: &[ArtifactRule] = &[
    ArtifactRule {
        dir_name: "node_modules",
        markers: NODE,
        hint: None,
    },
    ArtifactRule {
        dir_name: ".next",
        markers: NODE,
        hint: None,
    },
    ArtifactRule {
        dir_name: ".nuxt",
        markers: NODE,
        hint: None,
    },
    ArtifactRule {
        dir_name: ".svelte-kit",
        markers: NODE,
        hint: None,
    },
    ArtifactRule {
        dir_name: ".turbo",
        markers: NODE,
        hint: None,
    },
    ArtifactRule {
        dir_name: ".parcel-cache",
        markers: NODE,
        hint: None,
    },
    ArtifactRule {
        dir_name: ".angular",
        markers: &["angular.json"],
        hint: None,
    },
    ArtifactRule {
        dir_name: "target",
        markers: &["Cargo.toml", "pom.xml"],
        hint: None,
    },
    ArtifactRule {
        dir_name: ".build",
        markers: &["Package.swift"],
        hint: None,
    },
    ArtifactRule {
        dir_name: "Pods",
        markers: &["Podfile"],
        hint: None,
    },
    ArtifactRule {
        dir_name: ".gradle",
        markers: GRADLE,
        hint: None,
    },
    ArtifactRule {
        dir_name: "build",
        markers: GRADLE_OR_FLUTTER,
        hint: None,
    },
    ArtifactRule {
        dir_name: ".dart_tool",
        markers: &["pubspec.yaml"],
        hint: None,
    },
    ArtifactRule {
        dir_name: ".zig-cache",
        markers: &["build.zig"],
        hint: None,
    },
    ArtifactRule {
        dir_name: ".venv",
        markers: PYTHON,
        hint: Some(ItemHint::VirtualEnv),
    },
    ArtifactRule {
        dir_name: "venv",
        markers: PYTHON,
        hint: Some(ItemHint::VirtualEnv),
    },
];

/// The rule for a folder with this name, if it is one a tool regenerates.
pub fn artifact_rule_for(dir_name: &str) -> Option<&'static ArtifactRule> {
    RULES.iter().find(|rule| rule.dir_name == dir_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_folders_have_rules_with_markers() {
        let node_modules = artifact_rule_for("node_modules").expect("rule");
        assert_eq!(node_modules.markers, &["package.json"]);
        let target = artifact_rule_for("target").expect("rule");
        assert!(target.markers.contains(&"Cargo.toml"));
        assert!(RULES.iter().all(|rule| !rule.markers.is_empty()));
    }

    #[test]
    fn virtual_envs_are_hinted() {
        assert_eq!(
            artifact_rule_for(".venv").and_then(|rule| rule.hint),
            Some(ItemHint::VirtualEnv)
        );
    }

    #[test]
    fn other_folders_have_no_rule() {
        for name in ["src", "dist", "Node_Modules", "targets", ".git"] {
            assert_eq!(artifact_rule_for(name), None, "{name}");
        }
    }
}
