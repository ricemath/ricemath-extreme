//! Coverage of the Go uncertainty forms. The test reads the C header and the Go source at run
//! time. It fails when a function with an uncertainty form (`_u` or `_propagate`; the `_f32`
//! form counts with its f64 form) has no `U` and no `Propagate` function in `go/` and is not in
//! the reasoned list below.

use std::collections::BTreeSet;

const HEADER: &str = include_str!("../capi/include/ricemath_extreme_uncertain.h");

/// Functions that cannot have a Go uncertainty form, each with its reason. Empty: every
/// function of the header has one.
const EXEMPT: &[(&str, &str)] = &[];

/// The base names (without `rm_extreme_`, `_f32`, `_u`, `_propagate`) of the header.
fn header_functions(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_extreme_") else {
            continue;
        };
        let base = rest
            .strip_suffix("_propagate")
            .or_else(|| rest.strip_suffix("_u"))
            .map(|b| b.strip_suffix("_f32").unwrap_or(b));
        if let Some(base) = base {
            names.insert(base.to_string());
        }
    }
    names
}

/// `gev_l_moments` becomes `GevLMoments`.
fn go_name(base: &str) -> String {
    base.split('_')
        .map(|p| {
            let mut c = p.chars();
            c.next().map_or(String::new(), |f| {
                f.to_ascii_uppercase().to_string() + c.as_str()
            })
        })
        .collect()
}

/// The functions of the header that have no `U` or no `Propagate` function in the Go sources
/// and no exemption.
fn missing(header: &str, sources: &[String]) -> Vec<String> {
    let exempt: BTreeSet<&str> = EXEMPT.iter().map(|(n, _)| *n).collect();
    let mut out = Vec::new();
    for base in header_functions(header) {
        if exempt.contains(base.as_str()) {
            continue;
        }
        let name = go_name(&base);
        let declared = |suffix: &str| {
            let head = format!("func {name}{suffix}(");
            sources
                .iter()
                .any(|s| s.lines().any(|l| l.starts_with(&head)))
        };
        if !(declared("U") && declared("Propagate")) {
            out.push(base);
        }
    }
    out
}

/// The non-test Go sources of `go/`.
fn read_sources() -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir("go").unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let is_go = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("go"));
        if is_go && !name.ends_with("_test.go") {
            out.push(std::fs::read_to_string(&path).unwrap());
        }
    }
    out
}

#[test]
fn every_function_with_an_uncertainty_form_has_one_in_go() {
    let found = header_functions(HEADER);
    assert!(
        found.len() >= 25,
        "the header lists {} functions",
        found.len()
    );
    let gone = missing(HEADER, &read_sources());
    assert!(gone.is_empty(), "no Go uncertainty form for: {gone:?}");
}

#[test]
fn the_exempt_list_gives_a_reason_and_names_header_functions() {
    let found = header_functions(HEADER);
    for (name, why) in EXEMPT {
        assert!(found.contains(*name), "{name} is not in the header");
        assert!(
            why.len() > 20 && !why.to_lowercase().contains("not written"),
            "{name}: {why}"
        );
    }
}

#[test]
fn the_test_fails_and_names_the_function_when_a_form_is_removed() {
    let sources = read_sources();
    for base in header_functions(HEADER) {
        let name = go_name(&base);
        for suffix in ["U", "Propagate"] {
            let from = format!("func {name}{suffix}(");
            let copy: Vec<String> = sources
                .iter()
                .map(|s| s.replace(&from, "func Removed("))
                .collect();
            assert_ne!(copy, sources, "{from} is not in go/");
            assert_eq!(
                missing(HEADER, &copy),
                vec![base.clone()],
                "removing {from} must report {base}"
            );
        }
    }
}

#[test]
fn a_header_function_with_no_go_form_is_reported() {
    let header = format!("{HEADER}\nint rm_extreme_gev_no_such_u(void);");
    assert_eq!(
        missing(&header, &read_sources()),
        vec!["gev_no_such".to_string()]
    );
}
