//! Repeatable batch measurements and checks of the published measurement table.

#[test]
fn benchmark_table_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    let document = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(document.contains("cargo test --offline --locked --release -j 2 --bench batch --features simd"));
    let rows: Vec<_> = document.lines().filter(|line| line.starts_with("| gpd_")).collect();
    assert_eq!(rows.len(), 18);
    for function in ["gpd_mean", "gpd_variance", "gpd_mean_excess"] {
        for width in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let prefix = format!("| {function} | {width} | {size} | ");
                let matches: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "{prefix}");
                for row in matches {
                    let cells: Vec<_> = row.split('|').map(str::trim).collect();
                    assert_eq!(cells.len(), 9);
                    for cell in cells.iter().skip(4).take(4) {
                        let value: f64 = cell.parse()?;
                        assert!(value.is_finite() && value > 0.0);
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn readme_explains_simd_feature() {
    let readme = include_str!("../README.md");
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits"));
    assert!(readme.contains("docs/benchmarks.md"));
}
