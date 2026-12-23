//! Measure the most frequently called scalar functions in Rust tests and examples.

use core::hint::black_box;
use core::time::Duration;
use ricemath_extreme::{Error, Float};
use std::io::{self, Write};
use std::time::Instant;

fn elapsed(mut call: impl FnMut()) -> f64 {
    for _ in 0..1000 {
        call();
    }
    let mut calls = 0_u32;
    let start = Instant::now();
    loop {
        for _ in 0..1000 {
            call();
        }
        calls += 1000;
        if start.elapsed() >= Duration::from_millis(100) {
            return start.elapsed().as_secs_f64() * 1e9 / f64::from(calls);
        }
    }
}

type Scalar<T> = fn(T, T, T, T) -> Result<T, Error>;

fn measure<T: Float>(width: &str, output: &mut impl Write) -> io::Result<()> {
    let [x, loc, scale, shape] = [3.0, 1.0, 2.0, 0.2].map(T::from_f64);
    let functions: [(&str, Scalar<T>); 3] = [
        ("gev_cdf", ricemath_extreme::gev_cdf::<T>),
        ("gev_sf", ricemath_extreme::gev_sf::<T>),
        ("gpd_mean_excess", ricemath_extreme::gpd_mean_excess::<T>),
    ];
    for (name, function) in functions {
        assert!(function(x, loc, scale, shape).is_ok());
        let ns = elapsed(|| {
            let _ = black_box(function(
                black_box(x),
                black_box(loc),
                black_box(scale),
                black_box(shape),
            ));
        });
        writeln!(output, "| plain::{name} | {width} | {ns:.2} |")?;
    }
    Ok(())
}

#[test]
#[ignore = "explicit timing run; default tests validate the published table"]
fn time_plain_calls() -> io::Result<()> {
    let mut output = io::stdout().lock();
    measure::<f32>("f32", &mut output)?;
    measure::<f64>("f64", &mut output)
}

#[test]
fn given_benchmark_document_when_checked_then_all_plain_measurements_are_present()
-> Result<(), Box<dyn core::error::Error>> {
    let document = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(document.contains("--bench plain_calls -- --ignored --nocapture"));
    for name in ["gev_cdf", "gev_sf", "gpd_mean_excess"] {
        for width in ["f32", "f64"] {
            let prefix = format!("| plain::{name} | {width} | ");
            let rows: Vec<_> = document
                .lines()
                .filter(|row| row.starts_with(&prefix))
                .collect();
            assert_eq!(rows.len(), 1, "{prefix}");
            for row in rows {
                let ns: f64 = row
                    .split('|')
                    .nth(3)
                    .ok_or("missing timing")?
                    .trim()
                    .parse()?;
                assert!(ns.is_finite() && ns > 0.0, "{row}");
            }
        }
    }
    Ok(())
}
