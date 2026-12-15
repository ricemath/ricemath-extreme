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
fn fixture_rows_both_types() {
    fixture_rows::<f64>();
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

/// Edge lanes: overflow, boundary shapes, zero scale, level below threshold, tiny scale.
fn edge_lanes<T: Float>() {
    let f = T::from_f64;
    let big = f(f64::MAX);
    let tiny = f(1e-300);
    let loc = [
        f(0.0),
        big,
        f(1.0),
        f(-1.0),
        f(0.0),
        f(5.0),
        f(0.0),
        f(0.0),
        f(2.0),
        f(3.0),
    ];
    let scale = [
        f(1.0),
        big,
        f(0.0),
        tiny,
        f(-1.0),
        f(1.0),
        f(2.0),
        f(1.0),
        f(1.0),
        f(1.0),
    ];
    let shape = [
        f(0.5),
        f(0.9999),
        f(0.0),
        f(-0.0),
        f(0.1),
        f(1.0),
        f(-5.0),
        f(0.4999),
        f(0.99),
        f(-0.5),
    ];
    let mut m = vec![Ok(T::ZERO); loc.len()];
    let mut v = m.clone();
    let mut e = m.clone();
    gpd_mean_batch(&loc, &scale, &shape, &mut m).unwrap();
    gpd_variance_batch(&loc, &scale, &shape, &mut v).unwrap();
    gpd_mean_excess_batch(&loc, &scale, &shape, &scale, &mut e).unwrap();
    for i in 0..loc.len() {
        assert!(
            same(&m[i], &gpd_mean(loc[i], scale[i], shape[i])),
            "mean {i}"
        );
        assert!(
            same(&v[i], &gpd_variance(loc[i], scale[i], shape[i])),
            "var {i}"
        );
        let want = gpd_mean_excess(loc[i], scale[i], shape[i], scale[i]);
        assert!(same(&e[i], &want), "excess {i}");
    }
}

#[test]
fn edge_lanes_have_scalar_bits() {
    edge_lanes::<f64>();
    edge_lanes::<f32>();
}

/// Without the feature the kernel is the scalar kernel.
#[cfg(not(feature = "simd"))]
#[test]
fn default_build_uses_the_scalar_kernel() {
    assert_eq!(batch_kernel(), "scalar");
}

/// Both kernels give the bits of the scalar function. Only this test uses the hook.
#[cfg(feature = "simd")]
#[test]
fn simd_and_scalar_kernels_have_equal_bits() {
    use ricemath_extreme::batch::force_scalar_kernel;
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    let expected = if std::is_x86_feature_detected!("avx2") {
        "avx2"
    } else {
        "scalar"
    };
    #[cfg(target_arch = "aarch64")]
    let expected = "neon";
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
    let expected = "scalar";
    force_scalar_kernel(false);
    assert_eq!(batch_kernel(), expected);
    for n in [0, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
        lanes::<f64>(n);
        lanes::<f32>(n);
    }
    edge_lanes::<f64>();
    edge_lanes::<f32>();
    rounding_lanes::<f64>();
    rounding_lanes::<f32>();
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    for n in [0, 1, 5, 64, 65, 200] {
        lanes::<f64>(n);
        lanes::<f32>(n);
    }
    edge_lanes::<f64>();
    edge_lanes::<f32>();
    force_scalar_kernel(false);
}

/// Given cancellation and subnormal lanes, SIMD must keep scalar rounding and signed zeros.
fn rounding_lanes<T: Float>() {
    let tiny = T::MIN_POSITIVE * T::EPSILON;
    let level = [T::ONE - T::EPSILON, T::ZERO, -T::ZERO, tiny, T::ONE];
    let threshold = [T::ZERO; 5];
    let scale = [T::ONE, tiny, T::MIN_POSITIVE, tiny, T::ONE];
    let shape = [-T::ONE - T::EPSILON, T::ZERO, -T::ZERO, -T::ONE, T::HALF];
    let mut mean = [Ok(T::ZERO); 5];
    let mut variance = mean;
    let mut excess = mean;
    gpd_mean_batch(&threshold, &scale, &shape, &mut mean).unwrap();
    gpd_variance_batch(&threshold, &scale, &shape, &mut variance).unwrap();
    gpd_mean_excess_batch(&level, &threshold, &scale, &shape, &mut excess).unwrap();
    for i in 0..5 {
        assert!(same(&mean[i], &gpd_mean(threshold[i], scale[i], shape[i])));
        assert!(same(
            &variance[i],
            &gpd_variance(threshold[i], scale[i], shape[i])
        ));
        assert!(same(
            &excess[i],
            &gpd_mean_excess(level[i], threshold[i], scale[i], shape[i])
        ));
    }
}

#[test]
fn cancellation_and_subnormal_lanes_have_scalar_bits() {
    rounding_lanes::<f64>();
    rounding_lanes::<f32>();
}
