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
    println!(
        "sample l1 = {} mm, l2 = {} mm, t3 = {}",
        sample.l1, sample.l2, sample.t3
    );
    let (loc, scale, shape) = (60.0, 12.0, 0.1);
    let model = gev_l_moments(loc, scale, shape)?;
    println!(
        "model l1 = {} mm, l2 = {} mm, t3 = {}",
        model.l1, model.l2, model.t3
    );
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
    println!(
        "GEV PWM: loc {} m, scale {} m, shape {}",
        pwm.loc, pwm.scale, pwm.shape
    );
    println!(
        "GEV MLE: loc {} m, scale {} m, shape {}",
        mle.loc, mle.scale, mle.shape
    );
    // Rain above 10 mm, original values (not excesses), sorted ascending.
    let peaks = [10.4_f64, 10.9, 11.5, 12.3, 13.1, 14.8, 17.0, 21.5];
    let pwm = gpd_fit_pwm(&peaks, 10.0)?;
    let mle = gpd_fit_mle(&peaks, 10.0)?;
    println!("GPD PWM: scale {} mm, shape {}", pwm.scale, pwm.shape);
    println!("GPD MLE: scale {} mm, shape {}", mle.scale, mle.shape);
    Ok(())
}

#[test]
fn mean_excess_for_threshold_selection_block_1() -> Result<(), ricemath_extreme::Error> {
    use ricemath_extreme::{gpd_mean_excess, mean_excess};
    // Daily rainfall in mm, any order.
    let data = [3.0_f64, 12.5, 7.0, 21.0, 9.5, 15.0, 11.0, 30.0, 5.5, 13.5];
    for threshold in [8.0, 10.0, 12.0] {
        let excess = mean_excess(&data, threshold)?;
        println!("threshold {threshold} mm: sample mean excess {excess} mm");
    }
    // Model line for a GPD fitted over 10 mm with scale 6 mm and shape 0.1.
    let model = gpd_mean_excess(12.0_f64, 10.0, 6.0, 0.1)?;
    println!("GPD mean excess over 12 mm: {model} mm");
    Ok(())
}

/// The how-to pages: file name and text.
const GUIDE_PAGES: [(&str, &str); 5] = [
    (
        "gev-gpd-probabilities-and-quantiles",
        include_str!("../docs/guide/gev-gpd-probabilities-and-quantiles.md"),
    ),
    (
        "return-levels-from-return-periods",
        include_str!("../docs/guide/return-levels-from-return-periods.md"),
    ),
    (
        "moments-and-l-moments",
        include_str!("../docs/guide/moments-and-l-moments.md"),
    ),
    (
        "fit-gev-gpd-parameters",
        include_str!("../docs/guide/fit-gev-gpd-parameters.md"),
    ),
    (
        "mean-excess-for-threshold-selection",
        include_str!("../docs/guide/mean-excess-for-threshold-selection.md"),
    ),
];

#[test]
fn guide_pages_have_the_listed_sections_and_are_linked() {
    // Given the README links, when each page is read, then it has every section and is short.
    let readme = include_str!("../README.md");
    for (name, page) in GUIDE_PAGES {
        assert!(
            readme.contains(&format!("(docs/guide/{name}.md)")),
            "{name}"
        );
        assert!(page.starts_with("# "), "{name}");
        assert!(page.lines().count() <= 70, "{name}");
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
    }
}

#[test]
fn guide_rust_blocks_match_executable_tests() {
    // Given each page block, when compared, then its test has the same body and name.
    let tests = include_str!("doc_examples.rs");
    for (name, page) in GUIDE_PAGES {
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert!(!blocks.is_empty(), "{name}");
        for (index, block) in blocks.iter().enumerate() {
            let body = block.split_once("```").map_or("", |(body, _)| body);
            let mut function = format!(
                "fn {}_block_{}() -> Result<(), ricemath_extreme::Error> {{\n",
                name.replace('-', "_"),
                index + 1
            );
            for line in body.lines() {
                function.push_str("    ");
                function.push_str(line);
                function.push('\n');
            }
            function.push_str("    Ok(())\n}\n");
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
    for (name, page) in GUIDE_PAGES {
        let mut rows = 0;
        for row in page.lines().filter(|row| {
            row.starts_with("| `g") || row.starts_with("| `mean") || row.starts_with("| `sample")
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
