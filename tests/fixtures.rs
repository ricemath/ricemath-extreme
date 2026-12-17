//! Checks of the fixture files themselves: every function of the plan has value rows and
//! error rows in both files, the tolerance factors have their floor, the samples are sorted,
//! and the hard cases of `PLAN.md` are there. This file reads the files with its own small
//! reader (it does not use `tests/common/`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// True when `python3` runs; the tests of the repository tools skip with a reason when it does not.
fn python_available() -> bool {
    std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_ok()
}

const FUNCTIONS: [&str; 27] = [
    "gev_pdf",
    "gev_ln_pdf",
    "gev_cdf",
    "gev_sf",
    "gev_quantile",
    "gev_mean",
    "gev_variance",
    "gpd_mean",
    "gpd_variance",
    "sample_l_moments",
    "gpd_pdf",
    "gpd_ln_pdf",
    "gpd_cdf",
    "gpd_sf",
    "gpd_quantile",
    "gev_return_level",
    "gpd_return_level",
    "gev_l_moments",
    "gpd_l_moments",
    "gev_fit_pwm",
    "gpd_fit_pwm",
    "gev_log_likelihood",
    "gpd_log_likelihood",
    "mean_excess",
    "gpd_mean_excess",
    "gpd_fit_mle",
    "gev_fit_mle",
];

fn lines(name: &str) -> Vec<Vec<String>> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_default();
    parse_lines(name, &text)
}

fn parse_lines(name: &str, text: &str) -> Vec<Vec<String>> {
    assert!(
        text.lines()
            .take_while(|line| line.starts_with('#'))
            .any(|line| line.starts_with("# generator: tools/oracle/gen_fixtures.py ")),
        "{name}: header"
    );
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn field(row: &[String], i: usize) -> &str {
    row.get(i).map_or("", String::as_str)
}

#[test]
fn every_function_has_value_and_error_rows_in_both_files() {
    for name in ["values.tsv", "values_f32.tsv"] {
        let mut seen: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for row in lines(name) {
            assert_eq!(row.len(), 13, "{name}: {row:?}");
            let f = FUNCTIONS
                .iter()
                .find(|&&f| f == field(&row, 0))
                .copied()
                .unwrap_or("unknown");
            assert!(f != "unknown", "{name}: unknown function {row:?}");
            let k: u32 = field(&row, 11).parse().unwrap_or(0);
            assert!(k >= 16 && k.is_power_of_two(), "{name}: k {row:?}");
            let e = seen.entry(f).or_default();
            if field(&row, 7) == "-" {
                e.0 += 1;
            } else {
                e.1 += 1;
            }
        }
        for f in FUNCTIONS {
            let (v, e) = seen.get(f).copied().unwrap_or_default();
            assert!(
                v > 0 && e > 0,
                "{name}: {f}: {v} value rows, {e} error rows"
            );
        }
    }
}

#[test]
fn samples_are_f32_values_and_sorted() {
    let mut by_name: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for row in lines("samples.tsv") {
        let text = field(&row, 2);
        let v: f64 = text.parse().unwrap_or(f64::NAN);
        let v32: f32 = text.parse().unwrap_or(f32::NAN);
        assert!(
            v.is_nan() || f64::from(v32).to_bits() == v.to_bits(),
            "{text}"
        );
        by_name
            .entry(field(&row, 0).to_string())
            .or_default()
            .push(v);
    }
    for (name, data) in &by_name {
        if name != "unsorted" && name != "nan" {
            assert!(data.windows(2).all(|w| w[0] <= w[1]), "{name}");
        }
    }
    let names: BTreeSet<&str> = by_name.keys().map(String::as_str).collect();
    for want in [
        "gev_a", "gev_c", "gev_far", "gpd_b", "gpd_c", "short", "unsorted", "flat",
    ] {
        assert!(names.contains(want), "{want}");
    }
}

#[test]
fn hard_cases_are_there() {
    let rows = lines("values.tsv");
    let has = |f: &str, col: usize, v: &str| {
        rows.iter()
            .any(|r| field(r, 0) == f && field(r, col) == v && field(r, 7) == "-")
    };
    // A shape near 0 (the limit branches), the shape 0 itself, and a far location.
    for f in ["gev_cdf", "gpd_cdf", "gev_quantile", "gev_return_level"] {
        assert!(has(f, 5, "1e-12") || has(f, 6, "1e-12"), "{f}");
    }
    assert!(has("gev_mean", 4, "1e-08") && has("gev_variance", 4, "-1e-15"));
    assert!(has("gev_cdf", 3, "1000000.0"));
    // The upper tail of the survival function and p next to 1.
    assert!(has("gev_quantile", 2, "0.9999999999999999"));
    assert!(
        rows.iter()
            .any(|r| field(r, 0) == "gev_fit_pwm" && field(r, 1) == "gev_c/shape")
    );
}

#[test]
fn density_comment_preserves_fixture_rows() {
    // Given the generator's density prefix, parsing must preserve every original row.
    for name in ["values.tsv", "values_f32.tsv"] {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(path).unwrap_or_default();
        let dense = format!("# density: 10\n{text}");
        assert_eq!(parse_lines(name, &dense), parse_lines(name, &text));
    }
}

#[test]
#[should_panic(expected = "missing.tsv: header")]
fn density_comment_requires_generator_header() {
    // Given density metadata alone, parsing must reject the missing provenance header.
    parse_lines("missing.tsv", "# density: 10\nfunction\tvariant\n");
}

#[test]
#[should_panic(expected = "misplaced.tsv: header")]
fn generator_header_must_precede_columns() {
    // Given a generator marker after the columns, parsing must reject it as data.
    parse_lines(
        "misplaced.tsv",
        "# density: 10\nfunction\tvariant\n# generator: tools/oracle/gen_fixtures.py 1.0\n",
    );
}

#[test]
fn fixture_checker_accepts_density_metadata_and_keeps_integrity_checks() {
    if !python_available() {
        eprintln!("skipped: python3 is not available");
        return;
    }
    // Given density metadata, the gate must accept provenance only before the columns.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let scratch = root
        .join("target")
        .join(format!("fixture-header-{}", std::process::id()));
    for folder in ["tools/oracle", "tests/fixtures", "src/generated"] {
        fs::create_dir_all(scratch.join(folder)).unwrap();
    }
    for name in [
        "tools/check_fixtures.py",
        "tools/oracle/formulas.py",
        "tools/oracle/gen_fixtures.py",
        "src/generated/consts.rs",
        "tests/fixtures/MANIFEST",
        "tests/fixtures/samples.tsv",
        "tests/fixtures/values.tsv",
        "tests/fixtures/values_f32.tsv",
    ] {
        fs::copy(root.join(name), scratch.join(name)).unwrap();
    }
    let path = scratch.join("tests/fixtures/values.tsv");
    let original = fs::read_to_string(&path).unwrap();
    let (_, body) = original.split_once('\n').unwrap();
    let cases = [
        (format!("# density: 10\n{original}"), false),
        (format!("# density: 10\n{body}"), true),
        (
            format!("# density: 10\n{body}\n# generator: tools/oracle/gen_fixtures.py 1.0\n"),
            true,
        ),
    ];
    for (text, header_error) in cases {
        fs::write(&path, text).unwrap();
        let output = Command::new("python3")
            .arg("-I")
            .arg(scratch.join("tools/check_fixtures.py"))
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{errors}");
        // Header flexibility must never bypass the MANIFEST digest check.
        assert!(errors.contains("sha256 differs from MANIFEST"), "{errors}");
        assert_eq!(
            errors.contains("generator header"),
            header_error,
            "{errors}"
        );
    }
    fs::remove_dir_all(scratch).unwrap();
}
