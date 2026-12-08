//! The README is the crate page on crates.io: it is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_the_crate_name_and_a_description() {
    // Given the README, when the first lines are read, then the name and a description come first.
    assert_eq!(README.lines().next(), Some("# ricemath-extreme"));
    let first_paragraph = README.lines().skip(1).find(|line| !line.trim().is_empty());
    assert!(
        first_paragraph.is_some_and(|line| !line.starts_with('#') && line.contains("calculates")),
        "the first paragraph must describe what the crate calculates"
    );
}

#[test]
fn readme_install_example_and_citations_are_in_order() {
    // Given the README, when the headings are read, then Install, Example and Citations are in order.
    let install = heading_position("## Install");
    let example = heading_position("## Example");
    let citations = heading_position("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
    assert!(README.contains("cargo add ricemath-extreme"));
    let install_at = install.unwrap_or(0);
    let add_at = README
        .find("cargo add ricemath-extreme")
        .unwrap_or(usize::MAX);
    assert!(install_at < add_at && Some(add_at) < example);
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no factory, branch, owner or publish-state text occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_other_languages_follow_the_example() {
    // Given the README, when Other languages exists, then it comes after Example.
    if let Some(other) = heading_position("## Other languages") {
        assert!(heading_position("## Example").is_some_and(|example| example < other));
    }
}

#[test]
fn readme_other_languages_have_a_header_status_and_link() {
    // Given the README, when Other languages is read, then each language has a header, status and link.
    let section = README
        .split_once("\n## Other languages\n")
        .and_then(|(_, rest)| rest.split_once("\n## ").map(|(section, _)| section))
        .unwrap_or_default();
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut previous = 0;
    for (header, document) in languages {
        let found = section.find(&format!("{header}\n"));
        assert!(found.is_some(), "missing {header}");
        let start = found.unwrap_or(0);
        assert!(start >= previous, "{header} is out of order");
        previous = start;
        let body = section
            .get(start + header.len()..)
            .unwrap_or_default()
            .split("\n### ")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{header} has no link"
        );
    }
}
