//! Release checks of the Java page: plain call first, plain calls unchanged, later uncertainty section.

use std::fs;

fn readme() -> String {
    fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/java/README.md")).unwrap_or_default()
}

#[test]
fn plain_call_comes_first_without_uncertainty() {
    let text = readme();
    let quick = text.find("## Quick start").expect("quick start");
    let unc = text
        .find("## Measured inputs and uncertainty")
        .expect("uncertainty section");
    assert!(quick < unc);
    let opening = &text[quick..text.find("## Read an error").expect("next section")];
    assert!(opening.contains("Extreme.gevReturnLevel(100.0, 10.0, 2.0, 0.1)"));
    let lower = opening.to_lowercase();
    for word in ["uncertain", "measured", "stddev", "propagation"] {
        assert!(!lower.contains(word), "opening section mentions {word}");
    }
}

#[test]
fn uncertainty_section_states_plain_calls_unchanged_and_side_by_side() {
    let text = readme();
    let sec = &text[text
        .find("## Measured inputs and uncertainty")
        .expect("section")..];
    let sec = &sec[..sec.find("## Functions not exposed").expect("end")];
    assert!(sec.contains("Plain calls do not change."));
    assert!(sec.contains("double plain = Extreme.gevReturnLevel(100.0, 10.0, 2.0, 0.1);"));
    for needle in [
        "Measured.exact(",
        "standard deviation",
        "correlation",
        "plain-argument order",
        "near_limit",
        "unavailable",
        "NO_VALUE",
        "warnings()",
    ] {
        assert!(sec.contains(needle), "missing {needle}");
    }
}

#[test]
fn java_sources_keep_plain_and_measured_overloads() {
    let src = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/java/src/main/java/com/ricemath/extreme/Extreme.java"
    ))
    .unwrap_or_default();
    assert!(src.contains("public static double gevReturnLevel(double"));
    assert!(src.contains("public static float gevReturnLevel(float"));
    assert!(src.contains("public static Propagation gevReturnLevel(Measured period"));
}
