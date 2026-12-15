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
fn readme_starts_with_the_crate_name_languages_and_a_description() {
    // Given the README, when the first lines are read, then the name, the Languages line and the description come before Install.
    assert_eq!(README.lines().next(), Some("# ricemath-extreme"));
    let languages = README.find("**Languages:**");
    let description = README.find("`ricemath-extreme` is a Rust crate. It calculates");
    let install = heading_position("## Install");
    assert!(languages.is_some() && description.is_some() && install.is_some());
    assert!(languages < description && description < install);
}

#[test]
fn readme_sections_are_in_order() {
    // Given the README, when the headings are read, then they follow the planned order.
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut previous = 0;
    for heading in headings {
        let at = heading_position(heading);
        assert!(at.is_some(), "missing {heading}");
        let at = at.unwrap_or(0);
        assert!(at > previous, "{heading} is out of order");
        previous = at;
    }
    let install = heading_position("## Install").unwrap_or(0);
    let add_at = README
        .find("cargo add ricemath-extreme")
        .unwrap_or(usize::MAX);
    assert!(install < add_at && add_at < heading_position("## Quick start").unwrap_or(0));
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
fn readme_has_no_other_languages_section_and_no_progress_status() {
    // Given the README, when it is searched, then the old section and its status text are gone.
    assert!(heading_position("## Other languages").is_none());
    assert!(!README.contains("not yet published"));
}

#[test]
fn readme_release_notes_have_dates_and_the_footer_is_complete() {
    // Given the README, when the end is read, then dates, home page, licence and the page marker are there.
    let notes = README
        .split_once("\n## Release notes\n")
        .and_then(|(_, rest)| rest.split_once("\n## "))
        .map_or("", |(notes, _)| notes);
    assert!(notes.contains("### 0.1.2 (2026-12-14)"));
    assert!(notes.contains("### 0.1.1 (2026-12-08)"));
    assert!(notes.contains("### 0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.1") < notes.find("0.1.0"), "newest first");
    assert!(notes.contains("/blob/main/CHANGELOG.md"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given the README, when its links are read, then each is an https link or a # link.
    for rest in README.split("](").skip(1) {
        let link = rest.split_once(')').map_or("", |(link, _)| link);
        assert!(
            link.starts_with("https://") || link.starts_with('#'),
            "relative link {link:?}"
        );
    }
}
