//! Coverage of the Ada measured forms. The test reads the C header and fails when a function
//! with an uncertainty form (`_u` or `_propagate`; the `_f32` form counts with its f64 form)
//! has no measured overload in `ada/src/` and is not in the reasoned list below.

use std::collections::BTreeSet;

const HEADER: &str = include_str!("../capi/include/ricemath_extreme_uncertain.h");

/// Functions that cannot have an Ada uncertainty form, each with its reason. Empty: every
/// function of the header has one.
const EXEMPT: &[(&str, &str)] = &[];

/// The Ada source files that hold the generated measured overloads.
const UNITS: &[&str] = &["gev", "gpd", "moments", "return_level", "threshold"];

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

/// `gev_l_moments` becomes `Gev_L_Moments`.
fn ada_name(base: &str) -> String {
    base.split('_')
        .map(|p| {
            let mut c = p.chars();
            c.next().map_or(String::new(), |f| {
                f.to_ascii_uppercase().to_string() + c.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join("_")
}

/// The functions of the header that have no overload in the specs and no exemption.
fn missing(header: &str, specs: &[String]) -> Vec<String> {
    let exempt: BTreeSet<&str> = EXEMPT.iter().map(|(n, _)| *n).collect();
    let mut out = Vec::new();
    for base in header_functions(header) {
        if exempt.contains(base.as_str()) {
            continue;
        }
        let name = ada_name(&base);
        let declared = specs.iter().any(|spec| {
            spec.lines().zip(spec.lines().skip(1)).any(|(a, b)| {
                a.trim() == format!("function {name}") && b.contains("Types.Measured")
                    || a.trim().starts_with(&format!("function {name} ("))
                        && a.contains("Types.Measured")
            })
        });
        // The C import of both precisions must exist as well.
        let imports = |label: &str| {
            specs
                .iter()
                .any(|s| s.contains(&format!("function {name}_{label}")))
        };
        if !(declared && imports("F64") && imports("F32")) {
            out.push(base);
        }
    }
    out
}

fn read_specs() -> Vec<String> {
    let mut specs: Vec<String> = UNITS
        .iter()
        .map(|u| std::fs::read_to_string(format!("ada/src/ricemath_extreme-{u}.ads")).unwrap())
        .collect();
    specs.push(std::fs::read_to_string("ada/src/ricemath_extreme-c_uncertain.ads").unwrap());
    specs
}

#[test]
fn every_function_with_an_uncertainty_form_has_one_in_ada() {
    let found = header_functions(HEADER);
    assert!(
        found.len() >= 25,
        "the header lists {} functions",
        found.len()
    );
    let gone = missing(HEADER, &read_specs());
    assert!(gone.is_empty(), "no Ada uncertainty form for: {gone:?}");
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
fn the_test_fails_when_a_form_is_removed() {
    for unit in UNITS {
        for base in header_functions(HEADER) {
            let name = ada_name(&base);
            let mut specs = read_specs();
            let i = UNITS.iter().position(|u| u == unit).unwrap();
            // Remove the overload declaration of one function from one unit.
            let before = specs[i].clone();
            specs[i] = before.replace(&format!("   function {name}\n"), "   function Removed\n");
            specs[i] = specs[i].replace(&format!("function {name} ("), "function Removed (");
            if specs[i] != before {
                assert!(
                    missing(HEADER, &specs).contains(&base),
                    "{base} removal not found"
                );
            }
        }
    }
}

#[test]
fn a_header_function_with_no_ada_form_is_reported() {
    let header = format!("{HEADER}\nint rm_extreme_gev_no_such_u(void);");
    assert_eq!(
        missing(&header, &read_specs()),
        vec!["gev_no_such".to_string()]
    );
}
