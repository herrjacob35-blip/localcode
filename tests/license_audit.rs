// SPDX-License-Identifier: Apache-2.0
//! Enforces source headers and the dependency-free Cargo manifest.

use std::fs;
use std::path::{Path, PathBuf};

const HEADER: &str = "// SPDX-License-Identifier: Apache-2.0";

#[test]
fn all_rust_sources_have_the_license_header() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut sources = Vec::new();
    collect_rust_sources(&root, &mut sources);
    assert!(!sources.is_empty(), "expected Rust source files");
    for source in sources {
        let contents = fs::read_to_string(&source)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", source.display()));
        assert!(
            contents.lines().next() == Some(HEADER),
            "missing SPDX header in {}",
            source.display()
        );
    }
}

#[test]
fn cargo_dependency_sections_are_empty() {
    let manifest = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("Cargo.toml should be readable");
    let mut section = "";
    let mut found = [false; 3];
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = &line[1..line.len() - 1];
            for (index, expected) in ["dependencies", "dev-dependencies", "build-dependencies"]
                .iter()
                .enumerate()
            {
                if section == *expected {
                    found[index] = true;
                }
            }
        } else if ["dependencies", "dev-dependencies", "build-dependencies"].contains(&section)
            && !line.is_empty()
            && !line.starts_with('#')
        {
            panic!("dependency entry is forbidden in [{section}]: {line}");
        }
    }
    assert!(found.into_iter().all(|section| section));
}

fn collect_rust_sources(directory: &Path, sources: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("cannot list {}: {error}", directory.display()));
    for entry in entries {
        let path = entry
            .unwrap_or_else(|error| panic!("cannot read directory entry: {error}"))
            .path();
        if path
            .file_name()
            .is_some_and(|name| name == ".git" || name == "target")
        {
            continue;
        }
        if path.is_dir() {
            collect_rust_sources(&path, sources);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            sources.push(path);
        }
    }
}
