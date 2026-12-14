//! The batch functions: each lane has the bits or the error of the scalar function.

mod common;

use common::Out;
use ricemath_extreme::batch::{
    BatchError, batch_kernel, gpd_mean_batch, gpd_mean_excess_batch, gpd_variance_batch,
};
use ricemath_extreme::{Error, Float, gpd_mean, gpd_mean_excess, gpd_variance};

/// Same bits for a value, same error otherwise.
fn same<T: Float>(a: &Result<T, Error>, b: &Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => {
            format!("{x:?}") == format!("{y:?}") && x.to_f64().to_bits() == y.to_f64().to_bits()
        }
        _ => a == b,
    }
}

/// One lane through the batch function must equal the scalar function, for each fixture row.
fn fixture_rows<T: Float>() {
    let mut rows = 0;
    rows += common::replay::<T, _>("gpd_mean", |_, a| {
        let mut out = [Ok(T::ZERO)];
        gpd_mean_batch(&a[0..1], &a[1..2], &a[2..3], &mut out).unwrap();
        assert!(same(&out[0], &gpd_mean(a[0], a[1], a[2])));
        out[0].map(Out::Value)
    })
    .counts()
    .0;
    rows += common::replay::<T, _>("gpd_variance", |_, a| {
        let mut out = [Ok(T::ZERO)];
        gpd_variance_batch(&a[0..1], &a[1..2], &a[2..3], &mut out).unwrap();
        assert!(same(&out[0], &gpd_variance(a[0], a[1], a[2])));
        out[0].map(Out::Value)
    })
    .counts()
    .0;
    rows += common::replay::<T, _>("gpd_mean_excess", |_, a| {
        let mut out = [Ok(T::ZERO)];
        gpd_mean_excess_batch(&a[0..1], &a[1..2], &a[2..3], &a[3..4], &mut out).unwrap();
        assert!(same(&out[0], &gpd_mean_excess(a[0], a[1], a[2], a[3])));
        out[0].map(Out::Value)
    })
    .counts()
    .0;
    assert!(rows > 100);
}

#[test]
fn fixture_rows_f64() {
    fixture_rows::<f64>();
}

#[test]
fn fixture_rows_f32() {
    fixture_rows::<f32>();
}

/// Lane inputs for lane `i`; lane 3 of each run is NaN, lane 5 is infinite, lane 7 is invalid.
fn inputs<T: Float>(n: usize) -> [Vec<T>; 4] {
    let mut v: [Vec<T>; 4] = Default::default();
    for i in 0..n {
        let f = |x: f64| T::from_f64(x);
        let t = f(f64::from(u32::try_from(i).unwrap()) * 0.01);
        let mut row = [f(1.0) + t, t, f(2.0) + t, f(-0.3) + t * f(0.5)];
        match i % 11 {
            3 => row[3] = f(f64::NAN),
            5 => row[2] = f(f64::INFINITY),
            7 => row[2] = f(-1.0),
            _ => {}
        }
        for (col, x) in v.iter_mut().zip(row) {
            col.push(x);
        }
    }
    v
}

fn lanes<T: Float>(n: usize) {
    let [l, t, s, k] = inputs::<T>(n);
    let blank = vec![Ok(T::ZERO); n];
    let mut o = blank.clone();
    gpd_mean_batch(&t, &s, &k, &mut o).unwrap();
    for i in 0..n {
        assert!(same(&o[i], &gpd_mean(t[i], s[i], k[i])), "mean {n} {i}");
    }
    let mut o = blank.clone();
    gpd_variance_batch(&t, &s, &k, &mut o).unwrap();
    for i in 0..n {
        assert!(
            same(&o[i], &gpd_variance(t[i], s[i], k[i])),
            "variance {n} {i}"
        );
    }
    let mut o = blank;
    gpd_mean_excess_batch(&l, &t, &s, &k, &mut o).unwrap();
    for i in 0..n {
        assert!(
            same(&o[i], &gpd_mean_excess(l[i], t[i], s[i], k[i])),
            "excess {n} {i}"
        );
    }
    if n > 7 {
        assert!(o[3].is_err() && o[5].is_err() && o[7].is_err());
        assert!(o[0].is_ok());
    }
}

#[test]
fn lane_counts() {
    for n in [0, 1, 63, 64, 65, 200] {
        lanes::<f64>(n);
        lanes::<f32>(n);
    }
}

#[test]
fn length_errors_write_nothing() {
    let two = [1.0_f64, 2.0];
    let three = [1.0_f64, 2.0, 3.0];
    let mark = Ok(-7.0_f64);
    let mut out = [mark; 3];
    let err = |name, found| {
        Err(BatchError::LengthMismatch {
            name,
            expected: 3,
            found,
        })
    };
    assert_eq!(
        gpd_mean_batch(&two, &three, &three, &mut out),
        err("loc", 2)
    );
    assert_eq!(
        gpd_mean_batch(&three, &two, &three, &mut out),
        err("scale", 2)
    );
    assert_eq!(
        gpd_mean_batch(&three, &three, &two, &mut out),
        err("shape", 2)
    );
    assert_eq!(
        gpd_variance_batch(&three, &three, &two, &mut out),
        err("shape", 2)
    );
    assert_eq!(
        gpd_mean_excess_batch(&two, &three, &three, &three, &mut out),
        err("level", 2)
    );
    assert_eq!(
        gpd_mean_excess_batch(&three, &two, &three, &three, &mut out),
        err("threshold", 2)
    );
    assert_eq!(
        gpd_mean_excess_batch(&three, &three, &two, &three, &mut out),
        err("scale", 2)
    );
    assert_eq!(
        gpd_mean_excess_batch(&three, &three, &three, &two, &mut out),
        err("shape", 2)
    );
    let mut short = [mark; 2];
    assert_eq!(
        gpd_mean_batch(&three, &three, &three, &mut short),
        Err(BatchError::LengthMismatch {
            name: "loc",
            expected: 2,
            found: 3
        })
    );
    assert_eq!(out, [mark; 3]);
    assert_eq!(short, [mark; 2]);
}

#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
