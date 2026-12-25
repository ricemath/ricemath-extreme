//! Checks of the MATLAB measured-input binding that need no Octave: the generated table against
//! the C header, the gateway wording, and the structure of `docs/matlab.md`. The Octave run is in
//! `matlab/tests/test_measured.m`.

const TABLE: &str = include_str!("../matlab/generated/ricemath_extreme_mex_table.h");
const CORE: &str = include_str!("../matlab/src/mex_core.c");
const WRAP: &str = include_str!("../matlab/src/ricemath_extreme_call.m");
const DOC: &str = include_str!("../docs/matlab.md");
const HEADER: &str = include_str!("../capi/include/ricemath_extreme_uncertain.h");
const REFERENCE: &str = include_str!("data/uncertain_reference.tsv");

/// Names that the C header declares with a double `_propagate` call.
fn propagate_names() -> Vec<String> {
    let mut names: Vec<String> = HEADER
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_extreme_"))
        .filter_map(|l| l.split_once("_propagate("))
        .map(|(n, _)| n.to_owned())
        .filter(|n| !n.ends_with("_f32"))
        .collect();
    names.sort();
    names
}

#[test]
fn every_propagate_call_has_a_gateway_row() {
    let names = propagate_names();
    assert_eq!(names.len(), 25, "{names:?}");
    for name in &names {
        assert!(
            TABLE.contains(&format!("rm_mex_prop_{name},")),
            "{name} has no measured gateway row"
        );
        assert!(
            TABLE.contains(&format!("rm_extreme_{name}_propagate(")),
            "{name} has no thunk"
        );
    }
}

#[test]
fn every_reference_function_is_in_the_gateway() {
    let mut seen = 0;
    for line in REFERENCE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let row = line.split('\t').next().unwrap_or("");
        let name = match row.rsplit_once('_') {
            Some((base, "0" | "1" | "2")) if base.ends_with("gradient") => base.to_owned(),
            Some((base, "l1" | "l2" | "l3")) => format!("{base}_l_moments"),
            _ if row.len() == 6 && row.ends_with(['1', '2', '3']) => {
                format!("{}_l_moments", &row[..3])
            }
            _ => row.to_owned(),
        };
        assert!(
            TABLE.contains(&format!("rm_mex_prop_{name},")),
            "{name} is in the reference but not in the gateway"
        );
        seen += 1;
    }
    assert!(seen > 400);
}

#[test]
fn gateway_looks_at_structs_only_after_the_plain_path_cannot_apply() {
    for text in [
        "has_struct(nrhs, prhs)",
        "is a struct array",
        "std_dev: std_dev of %s must be finite and not negative",
        "ricemath:extreme:near_limit",
        "mxGetNaN()",
        "\"unavailable\"",
    ] {
        assert!(CORE.contains(text), "mex_core.c lacks {text:?}");
    }
    assert!(WRAP.contains("isstruct"));
    let plain = CORE.find("read_args(entry, nrhs, prhs, &args)").unwrap();
    let measured = CORE.find("call_measured(entry, nlhs").unwrap();
    assert!(
        measured < plain,
        "the struct branch is a guarded early exit"
    );
}

#[test]
fn usage_page_has_plain_usage_first_and_a_later_measured_section() {
    let heading = DOC
        .find("\n## Measured inputs\n")
        .expect("measured section");
    // Two function summaries say "how uncertain a return level is": that is not this feature.
    let before = DOC[..heading].to_owned();
    for word in ["Uncertain", "std_dev", "measured input"] {
        assert!(!before.contains(word), "plain part mentions {word}");
    }
    assert!(DOC.find("\n## Quick start\n").unwrap() < heading);
    let section = &DOC[heading..DOC.find("\n## Release notes\n").unwrap()];
    assert!(section.matches("```matlab").count() >= 2);
    for text in [
        "side by side",
        "The plain call is unchanged",
        "independent",
        "gradient",
        "covariance",
        "near_limit",
        "unavailable",
        "stored in a plain `double` cannot be recognized",
    ] {
        assert!(section.contains(text), "section lacks {text:?}");
    }
    assert!(section.find("plain = ").unwrap() < section.find("measured = ").unwrap());
}
