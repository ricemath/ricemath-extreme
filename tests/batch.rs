//! The batch functions: each lane has the bits or the error of the scalar function.

mod common;

use std::sync::Mutex;

use common::Out;
use ricemath_extreme::batch::{
    BatchError, batch_kernel, force_scalar_kernel, gpd_mean_batch, gpd_mean_excess_batch,
    gpd_variance_batch,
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

/// Tests that force the kernel run one at a time.
static KERNEL: Mutex<()> = Mutex::new(());

/// Runs `body` with the scalar kernel forced, then with the kernel that the processor gives.
fn both_kernels(body: impl Fn()) {
    let _guard = KERNEL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    body();
    force_scalar_kernel(false);
    let name = batch_kernel();
    assert!(name == "scalar" || (cfg!(feature = "simd") && name == "avx2"));
    body();
}

#[test]
fn fixture_rows_both_types() {
    both_kernels(|| {
        fixture_rows::<f64>();
        fixture_rows::<f32>();
    });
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
    let mut o = vec![Ok(T::ZERO); n];
    let mut p = o.clone();
    let mut q = o.clone();
    gpd_mean_batch(&t, &s, &k, &mut p).unwrap();
    gpd_variance_batch(&t, &s, &k, &mut q).unwrap();
    gpd_mean_excess_batch(&l, &t, &s, &k, &mut o).unwrap();
    for i in 0..n {
        assert!(same(&p[i], &gpd_mean(t[i], s[i], k[i])), "mean {n} {i}");
        assert!(same(&q[i], &gpd_variance(t[i], s[i], k[i])), "var {n} {i}");
        let want = gpd_mean_excess(l[i], t[i], s[i], k[i]);
        assert!(same(&o[i], &want), "excess {n} {i}");
    }
    if n > 7 {
        assert!(o[0].is_ok() && o[3].is_err() && o[5].is_err() && o[7].is_err());
    }
}

#[test]
fn lane_counts() {
    both_kernels(|| {
        for n in [0, 1, 3, 4, 5, 63, 64, 65, 200] {
            lanes::<f64>(n);
            lanes::<f32>(n);
        }
    });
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
    let (t, w) = (&three[..], &two[..]);
    assert_eq!(gpd_mean_batch(w, t, t, &mut out), err("loc", 2));
    assert_eq!(gpd_mean_batch(t, w, t, &mut out), err("scale", 2));
    assert_eq!(gpd_mean_batch(t, t, w, &mut out), err("shape", 2));
    assert_eq!(gpd_variance_batch(t, t, w, &mut out), err("shape", 2));
    let e = gpd_mean_excess_batch;
    assert_eq!(e(w, t, t, t, &mut out), err("level", 2));
    assert_eq!(e(t, w, t, t, &mut out), err("threshold", 2));
    assert_eq!(e(t, t, w, t, &mut out), err("scale", 2));
    assert_eq!(e(t, t, t, w, &mut out), err("shape", 2));
    assert_eq!(out, [mark; 3]);
}
