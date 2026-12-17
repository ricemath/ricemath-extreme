//! Repeatable batch measurements and checks of the published measurement table.

#[test]
fn benchmark_table_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    let document = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(
        document
            .contains("cargo test --offline --locked --release -j 2 --bench batch --features simd")
    );
    assert!(document.contains(
        "| Function | Type | Lanes | Scalar loop ns | Scalar batch ns | SIMD batch ns | Gain |"
    ));
    let rows: Vec<_> = document
        .lines()
        .filter(|line| line.starts_with("| gpd_"))
        .collect();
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

#[cfg(feature = "simd")]
mod measurements {
    use core::hint::black_box;
    use core::time::Duration;
    use std::io::{self, Write};
    use std::time::Instant;

    use ricemath_extreme::batch::{
        batch_kernel, force_scalar_kernel, gpd_mean_batch, gpd_mean_excess_batch,
        gpd_variance_batch,
    };
    use ricemath_extreme::{Error, Float, gpd_mean, gpd_mean_excess, gpd_variance};

    /// Mean elapsed nanoseconds per call, after one warm-up call.
    fn elapsed(mut call: impl FnMut()) -> f64 {
        call();
        let start = Instant::now();
        let mut calls = 0_u32;
        loop {
            call();
            calls += 1;
            if start.elapsed() >= Duration::from_millis(50) {
                return start.elapsed().as_secs_f64() * 1e9 / f64::from(calls);
            }
        }
    }

    /// Both paths write the same caller-owned output, with setup outside the timer.
    fn measure<T: Float>(
        name: &str,
        width: &str,
        inputs: &[Vec<T>; 4],
        scalar: impl Fn([T; 4]) -> Result<T, Error>,
        batch: impl Fn(&[Vec<T>; 4], &mut [Result<T, Error>]),
        output: &mut impl Write,
    ) -> io::Result<()> {
        let [level, loc, scale, shape] = inputs;
        let size = level.len();
        let mut out = vec![Ok(T::ZERO); size];
        let scalar_ns = elapsed(|| {
            for ((((slot, a), b), c), d) in out
                .iter_mut()
                .zip(black_box(level))
                .zip(black_box(loc))
                .zip(black_box(scale))
                .zip(black_box(shape))
            {
                *slot = scalar([*a, *b, *c, *d]);
            }
            black_box(&out);
        });
        let reference = out.clone();
        force_scalar_kernel(true);
        let batch_ns = elapsed(|| {
            batch(black_box(inputs), black_box(&mut out));
            black_box(&out);
        });
        assert_same(&reference, &out);
        force_scalar_kernel(false);
        let simd_ns = elapsed(|| {
            batch(black_box(inputs), black_box(&mut out));
            black_box(&out);
        });
        assert_same(&reference, &out);
        writeln!(
            output,
            "| {name} | {width} | {size} | {scalar_ns:.2} | {batch_ns:.2} | {simd_ns:.2} | {:.3} |",
            batch_ns / simd_ns
        )
    }

    /// Conversion to f64 is exact for both supported types, including signed zero.
    fn assert_same<T: Float>(expected: &[Result<T, Error>], actual: &[Result<T, Error>]) {
        for (a, b) in expected.iter().zip(actual) {
            match (a, b) {
                (Ok(a), Ok(b)) => assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits()),
                _ => assert_eq!(a, b),
            }
        }
    }

    fn run<T: Float>(width: &str, output: &mut impl Write) -> io::Result<()> {
        for size in [64, 1000, 100_000] {
            // A repeating mix of valid lanes; all constants are exactly representable.
            let inputs = [4.0, 1.0, 2.0, 0.0].map(|base| {
                (0_u32..16)
                    .cycle()
                    .take(size)
                    .map(|i| T::from_f64(base + f64::from(i) / 64.0))
                    .collect()
            });
            measure(
                "gpd_mean",
                width,
                &inputs,
                |[_, loc, scale, shape]| gpd_mean(loc, scale, shape),
                |[_, loc, scale, shape], out| {
                    assert!(gpd_mean_batch(loc, scale, shape, out).is_ok());
                },
                output,
            )?;
            measure(
                "gpd_variance",
                width,
                &inputs,
                |[_, loc, scale, shape]| gpd_variance(loc, scale, shape),
                |[_, loc, scale, shape], out| {
                    assert!(gpd_variance_batch(loc, scale, shape, out).is_ok());
                },
                output,
            )?;
            measure(
                "gpd_mean_excess",
                width,
                &inputs,
                |[level, loc, scale, shape]| gpd_mean_excess(level, loc, scale, shape),
                |[level, loc, scale, shape], out| {
                    assert!(gpd_mean_excess_batch(level, loc, scale, shape, out).is_ok());
                },
                output,
            )?;
        }
        Ok(())
    }

    #[test]
    #[ignore = "explicit timing run; requires a supported SIMD processor"]
    fn measure_batches() -> io::Result<()> {
        force_scalar_kernel(false);
        assert_ne!(batch_kernel(), "scalar", "SIMD is unavailable");
        let mut output = io::stdout().lock();
        writeln!(output, "Kernel: {}", batch_kernel())?;
        writeln!(
            output,
            "| Function | Type | Lanes | Scalar loop ns | Scalar batch ns | SIMD batch ns | Gain |"
        )?;
        writeln!(output, "|---|---|---|---|---|---|---|")?;
        run::<f32>("f32", &mut output)?;
        run::<f64>("f64", &mut output)
    }
}
