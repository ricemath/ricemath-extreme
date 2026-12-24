//! Checks of the Perl measured-input binding that need no Perl interpreter: the dispatch table
//! against the C header and the reference table, the error and warning wording in the binding
//! source, and the structure of `docs/perl.md`. The Perl run itself is in `perl/t/04-measured.t`.

const PM: &str = include_str!("../perl/lib/Math/RiceMath/Extreme.pm");
const FFI: &str = include_str!("../perl/lib/Math/RiceMath/Extreme/FFI.pm");
const DOC: &str = include_str!("../docs/perl.md");
const HEADER: &str = include_str!("../capi/include/ricemath_extreme_uncertain.h");
const REFERENCE: &str = include_str!("data/uncertain_reference.tsv");

/// The names of the `%measured` table of `Extreme.pm`.
fn measured_names() -> Vec<String> {
    let start = PM.find("my %measured = (").expect("measured table");
    let end = start + PM[start..].find(");").expect("end of table");
    let table = &PM[start..end];
    let mut names: Vec<String> = Vec::new();
    let qw_open = table.find("qw(").expect("qw list");
    let qw_end = qw_open + table[qw_open..].find(')').expect("qw end");
    names.extend(
        table[qw_open + 3..qw_end]
            .split_whitespace()
            .map(str::to_owned),
    );
    for line in table[qw_end..].lines() {
        if let Some((name, _)) = line.split_once("=>") {
            let name = name.trim();
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                names.push(name.to_owned());
            }
        }
    }
    names
}

#[test]
fn every_measured_name_has_a_perl_binding_and_a_c_propagate_call() {
    let names = measured_names();
    assert_eq!(names.len(), 25, "{names:?}");
    for name in &names {
        assert!(
            PM.contains(&format!("q{{{name}}}")),
            "{name} has no Perl binding"
        );
        for suffix in ["", "_f32"] {
            let call = format!("rm_extreme_{name}{suffix}_propagate(");
            assert!(HEADER.contains(&call), "{call} is not declared");
        }
    }
}

#[test]
fn every_reference_function_is_accepted_by_the_perl_binding() {
    let names = measured_names();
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
        let name = name.as_str();
        assert!(
            names.iter().any(|n| n == name),
            "{name} is in the reference but not in Perl"
        );
        seen += 1;
    }
    assert!(seen > 20);
}

#[test]
fn plain_path_is_kept_and_records_are_looked_at_only_for_references() {
    assert!(PM.contains("Math::RiceMath::Extreme::FFI::binding("));
    assert!(PM.contains("ref $_ && ref $_ ne q{ARRAY}"));
    let plain = PM.find("$bound ||=").expect("plain call");
    let measured = PM.find("measured_binding(").expect("measured call");
    assert!(
        measured < plain,
        "the record branch runs only inside the reference test"
    );
}

#[test]
fn binding_source_names_the_errors_warnings_and_unavailable_map() {
    for text in [
        "near_limit: ",
        "carp",
        "std_dev of $name must be finite and not negative",
        "field => q{std_dev}",
        "Uncertain objects are not accepted because they carry",
        "correlations that this call would lose",
        "unavailable",
        "_propagate",
        "undef, @out",
    ] {
        assert!(FFI.contains(text), "FFI.pm lacks {text:?}");
    }
}

#[test]
fn usage_page_has_plain_usage_first_and_a_later_measured_section() {
    let heading = DOC
        .find("\n## Measured inputs\n")
        .expect("measured section");
    let before = DOC[..heading].to_lowercase();
    for word in ["uncertain", "std_dev"] {
        assert!(!before.contains(word), "plain part mentions {word}");
    }
    assert!(DOC.find("\n## Quick start\n").unwrap() < heading);
    let section = &DOC[heading..DOC.find("\n## Release notes\n").unwrap()];
    assert!(section.matches("```perl").count() >= 2);
    for text in [
        "side by side",
        "The plain call is unchanged",
        "independent",
        "gradient",
        "covariance",
        "near_limit",
        "unavailable",
    ] {
        assert!(section.contains(text), "section lacks {text:?}");
    }
    let plain_call = section.find("my $plain").unwrap();
    let measured_call = section.find("my $measured").unwrap();
    assert!(plain_call < measured_call);
}
