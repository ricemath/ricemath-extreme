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

#[test]
fn gev_gpd_probabilities_and_quantiles_block_1() -> Result<(), ricemath_extreme::Error> {
    use ricemath_extreme::{gev_quantile, gev_sf, gpd_quantile, gpd_sf};
    // GEV of annual maximum water level in metres.
    let (loc, scale, shape) = (3.0_f64, 0.5, 0.1);
    let p_exceed = gev_sf(5.0, loc, scale, shape)?; // P(X > 5 m)
    let q99 = gev_quantile(0.99, loc, scale, shape)?; // metres
    println!("P(X > 5 m) = {p_exceed}, 0.99 quantile = {q99} m");
    // GPD of values above a threshold of 10 mm (loc is the threshold).
    let tail = gpd_sf(15.0_f64, 10.0, 2.0, 0.1)?;
    let median = gpd_quantile(0.5_f64, 10.0, 2.0, 0.1)?; // mm
    println!("P(Y > 15 mm | Y > 10 mm) = {tail}, median = {median} mm");
    Ok(())
}

#[test]
fn return_levels_from_return_periods_block_1() -> Result<(), ricemath_extreme::Error> {
    use ricemath_extreme::{gev_return_level, gpd_return_level};
    // Annual maxima in m/s: one block is one year, so period counts years.
    let annual = gev_return_level(100.0_f64, 25.0, 3.0, -0.1)?;
    println!("100-year wind speed from block maxima: {annual} m/s");
    // Daily values: period counts observations; rate is P(value > threshold).
    let period = 100.0 * 365.25; // observations in 100 years
    let rate = 0.02; // fraction of days above the threshold
    let daily = gpd_return_level(period, rate, 20.0, 2.5, -0.1)?;
    println!("100-year wind speed from exceedances: {daily} m/s");
    Ok(())
}

#[test]
fn moments_and_l_moments_block_1() -> Result<(), ricemath_extreme::Error> {
    use ricemath_extreme::{gev_l_moments, gev_mean, gev_variance, sample_l_moments};
    // Annual maximum rainfall in mm; the data must be sorted ascending.
    let mut data = [61.0_f64, 48.0, 90.0, 55.0, 72.0, 66.0, 120.0, 52.0];
    data.sort_unstable_by(f64::total_cmp);
    let sample = sample_l_moments(&data)?;
    println!("sample (l1 and l2 in mm): {sample:?}");
    let (loc, scale, shape) = (60.0, 12.0, 0.1);
    let model = gev_l_moments(loc, scale, shape)?;
    println!("model (l1 and l2 in mm): {model:?}");
    let mean = gev_mean(loc, scale, shape)?; // mm
    let variance = gev_variance(loc, scale, shape)?; // mm squared
    println!("mean = {mean} mm, variance = {variance} mm^2");
    Ok(())
}

#[test]
fn fit_gev_gpd_parameters_block_1() -> Result<(), ricemath_extreme::Error> {
    use ricemath_extreme::{gev_fit_mle, gev_fit_pwm, gpd_fit_mle, gpd_fit_pwm};
    // Annual maximum river level in m, sorted ascending (PWM needs this).
    let maxima = [2.1_f64, 2.4, 2.5, 2.8, 3.0, 3.1, 3.4, 3.9, 4.3, 5.2];
    let pwm = gev_fit_pwm(&maxima)?;
    let mle = gev_fit_mle(&maxima)?;
    println!("GEV (loc and scale in m): PWM {pwm:?}, MLE {mle:?}");
    // Rain above 10 mm, original values (not excesses), sorted ascending.
    let peaks = [10.4_f64, 10.9, 11.5, 12.3, 13.1, 14.8, 17.0, 21.5];
    let pwm = gpd_fit_pwm(&peaks, 10.0)?;
    let mle = gpd_fit_mle(&peaks, 10.0)?;
    println!("GPD (loc and scale in mm): PWM {pwm:?}, MLE {mle:?}");
    Ok(())
}

/// The how-to pages by file name.
const GUIDE_PAGES: [&str; 5] = [
    "gev-gpd-probabilities-and-quantiles",
    "return-levels-from-return-periods",
    "moments-and-l-moments",
    "fit-gev-gpd-parameters",
    "mean-excess-for-threshold-selection",
];

fn guide_page(name: &str) -> String {
    let path = format!("{}/docs/guide/{name}.md", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn guide_pages_have_sections_links_and_tested_blocks() {
    // Given a README link, when its page is read, then it is complete and its blocks are tests.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    for name in GUIDE_PAGES {
        let page = guide_page(name);
        assert!(
            readme.contains(&format!("(docs/guide/{name}.md)")),
            "{name}"
        );
        assert!(
            page.starts_with("# ") && page.lines().count() <= 70,
            "{name}"
        );
        for part in [
            "| Name | Unit | Valid range | Outside the range |",
            "\n## Handle errors\n",
            "\n## Accuracy\n",
            "\n## Avoid pitfalls\n",
            "\n## Related\n",
            "println!",
        ] {
            assert!(page.contains(part), "{name}: {part}");
        }
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert!(!blocks.is_empty(), "{name}");
        for (index, block) in blocks.iter().enumerate() {
            let body = block.split_once("```").map_or("", |(body, _)| body);
            let body: String = body.lines().flat_map(|line| ["    ", line, "\n"]).collect();
            let function = format!(
                "fn {}_block_{}() -> Result<(), ricemath_extreme::Error> {{\n{body}    Ok(())\n}}\n",
                name.replace('-', "_"),
                index + 1
            );
            assert!(tests.contains(&function), "{name} block {}", index + 1);
        }
    }
}

#[test]
fn guide_accuracy_rows_match_the_validation_report() {
    // Given an accuracy row, when compared with the report, then worst values and k agree.
    let report = include_str!("../docs/validation-report.json");
    let field = |line: &str, key: &str| -> Option<f64> {
        let rest = line.split_once(&format!("\"{key}\": "))?.1;
        rest.split([',', '}']).next()?.parse().ok()
    };
    for name in GUIDE_PAGES {
        let page = guide_page(name);
        let mut rows = 0;
        for row in page.lines().filter(|row| {
            row.starts_with("| `g")
                || row.starts_with("| `sample")
                || row.starts_with("| `mean_excess")
        }) {
            let cells: Vec<_> = row.split('|').map(str::trim).collect();
            let &[_, function, wide, narrow, bound, _] = cells.as_slice() else {
                continue;
            };
            let key = format!("\"{}\": {{", function.trim_matches('`'));
            let entry = report.split_once(&key).map_or("", |(_, rest)| rest);
            for (format, shown) in [("\"f32\"", narrow), ("\"f64\"", wide)] {
                let line = entry
                    .lines()
                    .skip(1)
                    .take(2)
                    .find(|line| line.trim_start().starts_with(format))
                    .unwrap_or_default();
                let worst = field(line, "worst").unwrap_or(f64::NAN);
                let value: f64 = shown.parse().unwrap_or(f64::NAN);
                // The pages round to three significant digits.
                assert!((value - worst).abs() <= 5e-3 * worst, "{name}: {row}");
                let k = field(line, "k").unwrap_or(f64::NAN);
                let limit: f64 = bound.parse().unwrap_or(f64::NAN);
                assert!((limit - k).abs() <= 5e-3 * k, "{name}: {row}");
            }
            rows += 1;
        }
        assert!(rows >= 2, "{name}");
    }
}

#[test]
fn guide_index_covers_readme_groups_and_questions() {
    // Given README task groups, when using the index, then each has a page and question map.
    let readme = include_str!("../README.md");
    let index = guide_page("index");
    let groups = readme
        .split_once("## What you can compute\n")
        .and_then(|(_, rest)| rest.split_once("## Install"))
        .map_or("", |(groups, _)| groups);
    assert!(index.contains("## Which function do I need?"));
    let questions = index
        .split_once("## Which function do I need?")
        .map_or("", |(_, rest)| rest);
    let mut count = 0;
    for group in groups.lines().filter(|line| line.starts_with("- [")) {
        let rest = group
            .split_once("](docs/guide/")
            .map_or("", |(_, rest)| rest);
        let page = rest.split_once(')').map_or("", |(page, _)| page);
        assert_ne!(page, "");
        assert!(guide_page(page.trim_end_matches(".md")).starts_with("# "));
        assert!(index.contains(&format!("({page})")), "{page}");
        assert!(questions.contains(&format!("({page})")), "{page}");
        count += 1;
    }
    assert_eq!(count, GUIDE_PAGES.len());
    for synonym in [
        "CDF",
        "survival",
        "quantile",
        "design",
        "L-skewness",
        "PWM",
        "MLE",
        "mean residual life",
    ] {
        assert!(
            questions.to_lowercase().contains(&synonym.to_lowercase()),
            "{synonym}"
        );
    }
}

#[test]
fn readme_and_all_guide_links_resolve_and_rust_blocks_run() -> std::io::Result<()> {
    // Given documentation, when links and Rust blocks are read, then targets exist and bodies run.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    let tests = include_str!("doc_examples.rs");
    for path in pages {
        let text = std::fs::read_to_string(&path)?;
        let parent = path.parent().unwrap_or(&root);
        for rest in text.split("](").skip(1) {
            let link = rest.split_once(')').map_or("", |(link, _)| link);
            assert!(!link.is_empty(), "empty link in {}", path.display());
            let target = link.split('#').next().unwrap_or_default();
            let target = if target.is_empty() {
                path.clone()
            } else {
                parent.join(target)
            };
            let resolved = target.canonicalize()?;
            assert!(resolved.starts_with(&root), "{}: {link}", path.display());
        }
        let name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        for (index, block) in text.split("```rust\n").skip(1).enumerate() {
            let body = block.split_once("```").map_or("", |(body, _)| body);
            let body: String = body.lines().flat_map(|line| ["    ", line, "\n"]).collect();
            let function = format!(
                "fn {}_block_{}() -> Result<(), ricemath_extreme::Error> {{\n{body}    Ok(())\n}}\n",
                name.to_lowercase().replace('-', "_"),
                index + 1
            );
            assert!(
                tests.contains(&function),
                "{} block {}",
                path.display(),
                index + 1
            );
        }
    }
    Ok(())
}

#[test]
fn mean_excess_for_threshold_selection_block_1() -> Result<(), ricemath_extreme::Error> {
    use ricemath_extreme::{Error, gpd_mean_excess, mean_excess};
    // Rainfall observations in mm, in any order and in their original units.
    let data = [16.0_f64, 8.0, 24.0, 10.0, 12.0];
    for threshold in [10.0, 12.0, 16.0] {
        let sample = mean_excess(&data, threshold)?; // mm above this threshold
        let model = gpd_mean_excess(threshold, 10.0, 5.0, 0.1)?; // mm above this level
        println!("threshold {threshold} mm: sample {sample} mm, model {model} mm");
        assert!(sample > 0.0 && model > 0.0);
    }
    // A threshold equal to the sample maximum leaves no strict exceedances.
    assert!(matches!(
        mean_excess(&data, 24.0),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

#[test]
fn every_public_function_documents_rule_unit_and_examples() {
    // Given every public function, when docs compile, then both widths and evaluation rules are explicit.
    let mut count = 0;
    for entry in std::fs::read_dir("src").expect("src directory") {
        let path = entry.expect("source entry").path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(path).expect("source text");
        let mut doc = String::new();
        for line in text.lines() {
            if line.starts_with("///") {
                doc.push_str(line);
                doc.push('\n');
            } else if let Some(signature) = line.strip_prefix("pub fn ") {
                let name = signature.split('<').next().expect("function name");
                for required in [
                    "Evaluation:",
                    "caller type and coefficients](crate#evaluation)",
                    "Units:",
                    "Provenance:",
                    &format!("{name}::<f32>"),
                    &format!("{name}::<f64>"),
                ] {
                    assert!(doc.contains(required), "{name}: missing {required}");
                }
                count += 1;
                doc.clear();
            } else if !line.starts_with("#[") {
                doc.clear();
            }
        }
    }
    assert_eq!(count, 51);
    let shared = include_str!("../src/lib.rs");
    assert!(shared.contains("# Evaluation") && shared.contains("before arithmetic"));
}

#[test]
fn scope_ledger_separates_implemented_additions_from_exclusions() {
    // Given implemented specs, when compared with the ledger, then additions and exclusions are distinct.
    let ledger = include_str!("../docs/sverif/expansion.md");
    let (implemented, exclusions) = ledger
        .split_once("## Implemented additions")
        .expect("implemented ledger")
        .1
        .split_once("## Remaining exclusions")
        .expect("exclusions ledger");
    for spec in "extremal_index gpd_profile l_kurtosis likelihood_info return_level_delta return_period rlargest_pp tail_index".split_whitespace() {
        let path = format!("{}/spec/{spec}.yaml", env!("CARGO_MANIFEST_DIR"));
        assert!(std::fs::read_to_string(path).expect("spec exists").contains("status: implemented"), "{spec}");
        assert!(implemented.contains(&format!("`spec/{spec}.yaml`")), "{spec}");
    }
    for remaining in
        "Covariates|non-stationary|random variate|Gumbel|declustering|GEV profile".split('|')
    {
        assert!(exclusions.contains(remaining), "{remaining}");
    }
}

/// Whether the constants of `T` hold their documented ranges.
fn constants<T: ricemath_extreme::Float>() -> bool {
    T::ZERO < T::HALF
        && T::HALF < T::ONE
        && T::ONE < T::TWO
        && T::NAN.is_nan()
        && T::INFINITY > T::MAX
        && T::EPSILON > T::ZERO
        && T::MIN_POSITIVE > T::ZERO
        && (T::MANTISSA_DIGITS == 24 || T::MANTISSA_DIGITS == 53)
}

#[test]
fn public_types_fields_and_constants_example() -> Result<(), ricemath_extreme::Error> {
    use ricemath_extreme::{
        Error, Float, LMoments, Params, VERSION, gev_fit_pwm, sample_l_moments,
    };
    // Given the public types, fields and constants, when used, then each compiles and holds its range.
    let data = [8.1_f64, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8];
    let fit: Params<f64> = gev_fit_pwm(&data)?;
    assert!(fit.loc.is_finite() && fit.scale > 0.0 && fit.shape.is_finite());
    let lm: LMoments<f64> = sample_l_moments(&data)?;
    assert!(lm.l1.is_finite() && lm.l2 > 0.0 && lm.l3.is_finite() && lm.t3.abs() < 1.0);
    let single: LMoments<f32> = sample_l_moments(&[1.0_f32, 2.0, 4.0])?;
    assert!(single.l2 > 0.0);
    let errors = [
        Error::InvalidInput {
            name: "scale",
            reason: "must be finite and greater than 0",
        },
        Error::NoValue {
            reason: "mean is infinite",
        },
        Error::NoConvergence {
            reason: "maximum likelihood",
        },
    ];
    for error in errors {
        let text = error.to_string();
        let shown = match error {
            Error::InvalidInput { name, reason } => text.contains(name) && text.contains(reason),
            Error::NoValue { reason } | Error::NoConvergence { reason } => text.contains(reason),
            _ => false,
        };
        assert!(shown, "{text}");
    }
    assert!(constants::<f32>() && constants::<f64>());
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    Ok(())
}

/// The public non-function items of `path` (types, fields, variants, constants) and their docs.
fn documented_items(path: &str) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(path).expect("source text");
    let (mut items, mut doc, mut container, mut variant) =
        (Vec::new(), String::new(), String::new(), String::new());
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("///") {
            doc.push_str(trimmed);
            doc.push('\n');
            continue;
        }
        if trimmed.starts_with("#[") {
            continue;
        }
        let indent = line.len() - trimmed.len();
        let first_word = |s: &str| {
            s.split(|c: char| !c.is_alphanumeric() && c != '_')
                .next()
                .unwrap_or_default()
                .to_owned()
        };
        let name = if indent == 0 {
            ["pub struct ", "pub enum ", "pub trait ", "pub const "]
                .iter()
                .find_map(|kw| trimmed.strip_prefix(kw))
                .map(|rest| {
                    if !trimmed.starts_with("pub const ") {
                        container = first_word(rest);
                    }
                    first_word(rest)
                })
        } else if doc.is_empty() || trimmed.contains("fn ") {
            None
        } else if indent == 4
            && let Some(rest) = trimmed.strip_prefix("pub ")
        {
            Some(format!("{container}.{}", first_word(rest)))
        } else if indent == 4
            && let Some(rest) = trimmed.strip_prefix("const ")
        {
            Some(format!("{container}::{}", first_word(rest)))
        } else if indent == 4 && trimmed.ends_with('{') {
            variant = format!("{container}::{}", first_word(trimmed));
            Some(variant.clone())
        } else if indent == 8 {
            Some(format!("{variant}.{}", first_word(trimmed)))
        } else {
            None
        };
        if let Some(name) = name.filter(|_| !doc.is_empty()) {
            items.push((name, doc.clone()));
        }
        doc.clear();
    }
    items
}

fn public_non_function_items() -> Vec<(String, String)> {
    ["src/types.rs", "src/error.rs", "src/float.rs", "src/lib.rs"]
        .iter()
        .flat_map(|path| documented_items(path))
        .collect()
}

#[test]
fn public_items_document_range_unit_and_provenance() {
    // Given every public type, field and constant, when its documentation is read, then it states range, unit and provenance.
    let items = public_non_function_items();
    for required in [
        "Params",
        "Params.scale",
        "LMoments.t3",
        "Error",
        "Error::InvalidInput.name",
        "Error::NoConvergence.reason",
        "Float",
        "Float::MANTISSA_DIGITS",
        "VERSION",
    ] {
        assert!(
            items.iter().any(|(name, _)| name == required),
            "not found: {required}"
        );
    }
    assert_eq!(items.len(), 29);
    for (name, doc) in &items {
        for tag in ["Range:", "Unit:", "Provenance:"] {
            assert!(doc.contains(tag), "{name}: missing {tag}");
        }
    }
}

/// Checks one row of the example map: its Rust example exists and each binding text occurs.
fn check_map_row(item: &str, cells: &[&str], tests: &str, example_sources: &[String]) {
    let rust = cells[1];
    if let Some(module) = rust
        .strip_prefix("doctest `")
        .and_then(|m| m.strip_suffix('`'))
    {
        let source = std::fs::read_to_string(module).expect("module of doctest");
        for width in ["f32", "f64"] {
            assert!(
                source.contains(&format!("{item}::<{width}>")),
                "{item}: no {width} doctest"
            );
        }
    } else {
        let test = rust.trim_matches('`');
        assert!(
            tests.contains(&format!("fn {test}()")),
            "{item}: no test {test}"
        );
    }
    for (cell, text) in cells[2..].iter().zip(&example_sources) {
        if *cell != "-" {
            assert!(
                text.contains(cell.trim_matches('`')),
                "{item}: {cell} not in example"
            );
        }
    }
}

#[test]
fn example_map_covers_every_public_item() {
    // Given the example-to-item map, when compared with the public items, then each item has a compiling example.
    let map = include_str!("../docs/sverif/example-map.md");
    let tests = include_str!("doc_examples.rs");
    let gate = include_str!("../tools/gate.sh");
    let files = [
        "capi/examples/example.c",
        "wasm/js/example.mjs",
        "go/example_test.go",
        "python/examples/example.py",
    ];
    let example_sources: Vec<String> = files
        .iter()
        .map(|f| std::fs::read_to_string(f).expect("binding example"))
        .collect();
    assert!(
        gate.contains(files[0])
            && gate.contains(files[1])
            && gate.contains("go test -race -count=1 ./...")
    );
    assert!(include_str!("../python/tests/test_example.py").contains("example.py"));
    assert!(example_sources[2].contains("// Output:"));
    let mut rows = std::collections::BTreeMap::new();
    for row in map.lines().filter(|line| line.starts_with("| `")) {
        let cells: Vec<&str> = row.trim_matches('|').split(" | ").map(str::trim).collect();
        if cells.len() != 6 {
            continue;
        }
        let item = cells[0].trim_matches('`');
        check_map_row(item, &cells, tests, &example_sources);
        assert!(
            rows.insert(item.to_owned(), cells[1..].join("|")).is_none(),
            "duplicate {item}"
        );
    }
    let mut public: Vec<String> = public_non_function_items()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    for entry in std::fs::read_dir("src").expect("src directory") {
        let text = std::fs::read_to_string(entry.expect("entry").path()).unwrap_or_default();
        public.extend(
            text.lines()
                .filter_map(|l| l.strip_prefix("pub fn "))
                .map(|s| s.split('<').next().unwrap_or_default().to_owned()),
        );
    }
    assert_eq!(public.len(), 80);
    for item in &public {
        assert!(rows.contains_key(item), "no example row for {item}");
    }
    assert_eq!(rows.len(), public.len());
    for (column, binding) in ["C", "Node", "Go", "ctypes"].iter().enumerate() {
        assert!(
            rows.values()
                .any(|r| r.split('|').nth(column + 1) != Some("-")),
            "{binding} column empty"
        );
    }
}
