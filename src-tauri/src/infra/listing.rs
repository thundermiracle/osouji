use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The entries directly inside `dir`, leaving out hidden ones such as `.DS_Store`.
pub fn visible_children(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut children = Vec::new();
    for entry in fs::read_dir(dir)? {
        let Ok(entry) = entry else {
            continue;
        };
        if entry.file_name().as_encoded_bytes().starts_with(b".") {
            continue;
        }
        children.push(entry.path());
    }
    Ok(children)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::Fixture;

    #[test]
    fn skips_hidden_entries() {
        let fixture = Fixture::new();
        fixture.file("dir/.DS_Store", 10);
        fixture.file("dir/visible/file", 10);
        fixture.file("dir/plain.log", 10);

        let mut names: Vec<String> = visible_children(&fixture.path("dir"))
            .expect("list")
            .iter()
            .map(|path| fixture.relative(path.to_str().expect("utf-8")))
            .collect();
        names.sort();

        assert_eq!(names, ["dir/plain.log", "dir/visible"]);
    }
}
