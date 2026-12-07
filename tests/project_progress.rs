//! Checks the factory-progress block of README.md: one pair of markers, in the right order,
//! after the first heading, with the progress heading inside. Reads only the README file.

use std::fs;

const START: &str = "<!-- factory-progress:start -->";
const END: &str = "<!-- factory-progress:end -->";

fn readme() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).expect("README.md")
}

#[test]
fn progress_markers_appear_exactly_once_in_order() {
    let text = readme();
    assert_eq!(text.matches(START).count(), 1, "one start marker");
    assert_eq!(text.matches(END).count(), 1, "one end marker");
    let s = text.find(START).expect("start");
    let e = text.find(END).expect("end");
    assert!(s < e, "start marker comes before end marker");
}

#[test]
fn progress_block_follows_the_first_heading() {
    let text = readme();
    let heading = text
        .find("\n# ")
        .map(|i| i + 1)
        .or_else(|| text.starts_with("# ").then_some(0));
    let heading = heading.expect("a first heading");
    let s = text.find(START).expect("start");
    assert!(heading < s, "block is after the first heading");
    assert!(
        text[s..].contains("## Factory progress"),
        "block has its heading"
    );
}

#[test]
fn progress_block_has_the_supplied_lines() {
    let text = readme();
    let s = text.find(START).expect("start");
    let e = text.find(END).expect("end");
    let block = &text[s..e];
    for line in [
        "Development branch: `dev-002`",
        "Commits main..dev-002: 16",
        "Commits to the 500 close: 484",
        "| 101 | 0 | 0 | 0 |",
        "- None recorded.",
        "In work now:\n- None.",
        "Last cycle close: dev-001 → dev-002 at 2026-12-05 03:45:19 UTC",
    ] {
        assert!(block.contains(line), "block contains {line:?}");
    }
}
