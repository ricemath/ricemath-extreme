//! README examples and documentation acceptance criteria, using the public crate API.

#[test]
fn readme_block_1() -> Result<(), ricemath_extreme::Error> {
    use ricemath_extreme::{gev_return_level, gev_sf};
    // Block maxima, in the same unit as loc and scale.
    let period = 100.0_f64;
    let loc = 10.0;
    let scale = 2.0;
    let shape = 0.1;
    let level = gev_return_level(period, loc, scale, shape)?;
    let exceedance = gev_sf(level, loc, scale, shape)?;
    assert!((exceedance * period - 1.0).abs() < 1e-12);
    assert!(level > loc);
    Ok(())
}

#[test]
fn readme_sections_and_complete_root_function_index() {
    // Given root exports, when the README is read, then every function has an index row.
    let readme = include_str!("../README.md");
    let headings = [
        "# ricemath-extreme\n",
        "## What you can compute\n",
        "## Install and compute a return level\n",
        "## Find a function\n",
        "## Check errors and input rules\n",
        "## Understand accuracy and validation\n",
        "## Citations and licence\n",
    ];
    let mut remainder = readme;
    for heading in headings {
        assert!(
            remainder.contains(heading),
            "missing or out-of-order heading: {heading}"
        );
        remainder = remainder.split_once(heading).map_or("", |(_, rest)| rest);
    }
    let source = include_str!("../src/lib.rs");
    let mut functions = Vec::new();
    for export in source.lines().filter(|line| line.starts_with("pub use ")) {
        if export.contains("error::") || export.contains("float::") || export.contains("types::") {
            continue;
        }
        let names = export.split_once("::").map_or("", |(_, names)| names);
        functions.extend(
            names
                .trim_matches(|c| matches!(c, '{' | '}' | ';'))
                .split(',')
                .map(str::trim),
        );
    }
    let rows: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("| `"))
        .collect();
    assert_eq!(rows.len(), functions.len());
    for name in functions {
        let prefix = format!("| `{name}` |");
        assert_eq!(
            rows.iter().filter(|row| row.starts_with(&prefix)).count(),
            1
        );
    }
    assert!(readme.contains("U²"));
    assert!(readme.contains("1/U"));
    assert!(readme.contains("dimensionless"));
}

#[test]
fn readme_rust_blocks_match_executable_tests() {
    // Given Rust examples, when published, then each body matches its running test verbatim.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let body = block.split_once("```").map_or("", |(body, _)| body);
        assert_eq!(body.lines().count(), 10);
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(tests.contains(&indented));
    }
}

#[test]
fn package_and_repository_search_metadata() {
    // Given metadata, when read, then descriptions and topic counts meet the limits.
    assert!(env!("CARGO_PKG_DESCRIPTION").len() <= 200);
    assert_ne!(env!("CARGO_PKG_DESCRIPTION"), "");
    let keywords: Vec<_> = include_str!("../Cargo.toml")
        .lines()
        .find(|line| line.starts_with("keywords = "))
        .unwrap_or_default()
        .split('"')
        .enumerate()
        .filter_map(|(i, part)| (i % 2 == 1).then_some(part))
        .collect();
    assert!(keywords.len() <= 5);
    assert!(
        keywords
            .iter()
            .all(|word| !word.is_empty()
                && word.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'))
    );
    let metadata =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/metadata.toml"));
    assert!(metadata.is_ok(), "repository search metadata must exist");
    let metadata = metadata.unwrap_or_default();
    let quoted_values = |key: &str| -> Vec<&str> {
        metadata
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .map_or_else(Vec::new, |value| {
                value
                    .split('"')
                    .enumerate()
                    .filter_map(|(i, part)| (i % 2 == 1).then_some(part))
                    .collect()
            })
    };
    let descriptions = quoted_values("description = ");
    assert_eq!(descriptions.len(), 1);
    assert!(
        descriptions
            .iter()
            .all(|value| !value.is_empty() && value.len() <= 350)
    );
    let topics = quoted_values("topics = ");
    assert!(!topics.is_empty() && topics.len() <= 20);
    assert!(topics.iter().all(|topic| {
        !topic.is_empty()
            && topic
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    }));
    assert!((10..=20).contains(&quoted_values("search_phrases = ").len()));
}
