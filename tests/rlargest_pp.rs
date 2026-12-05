//! r-largest and point process log-likelihoods: reference replay, route X and route P.

use ricemath_extreme::gev::gev_ln_pdf;
use ricemath_extreme::likelihood::{
    gev_log_likelihood, gev_r_largest_log_likelihood, point_process_log_likelihood,
};
use ricemath_extreme::{Error, Float};

fn parse<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn call<T: Float>(f: &str, data: &[T], a: [&str; 2], p: [T; 3]) -> Result<T, Error> {
    if f == "gev_r_largest_log_likelihood" {
        gev_r_largest_log_likelihood(data, a[0].parse().unwrap(), p[0], p[1], p[2])
    } else {
        point_process_log_likelihood(
            data,
            T::from_f64(a[0].parse().unwrap()),
            T::from_f64(a[1].parse().unwrap()),
            p[0],
            p[1],
            p[2],
        )
    }
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    let mut errors = [0; 2];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 12, "{line}");
        let num = |s: &str| T::from_f64(s.parse().unwrap());
        let data = parse::<T>(f[1]);
        let index = usize::from(f[0] == "point_process_log_likelihood");
        counts[index] += 1;
        let result = call(f[0], &data, [f[2], f[3]], [num(f[4]), num(f[5]), num(f[6])]);
        if f[7] != "-" {
            errors[index] += 1;
            match f[7].strip_prefix("InvalidInput:") {
                Some(name) => assert!(
                    matches!(result, Err(Error::InvalidInput { name: n, .. }) if n == name),
                    "{line}: {result:?}"
                ),
                None => assert!(matches!(result, Err(Error::NoValue { .. })), "{line}"),
            }
            continue;
        }
        let y = result.unwrap().to_f64();
        let n = |s: &str| s.parse::<f64>().unwrap();
        let (o, scale, k, x) = (n(f[8]), n(f[9]), n(f[10]), n(f[11]));
        assert!(k >= 256.0 && k.log2().fract() == 0.0, "{line}");
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((y - o).abs() <= bound, "O: {line}, got {y}");
        assert!((y - x).abs() <= bound + 1e-9 * scale, "X: {line}, got {y}");
    }
    assert_eq!(counts, [39, 30]);
    assert_eq!(errors, [9, 10]);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/rlargest_pp.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/rlargest_pp_f32.tsv"));
}

#[test]
fn r_one_equals_gev_bit_for_bit() {
    let data: [f64; 5] = [0.4, 1.7, -0.2, 0.9, 2.2];
    for xi in [-0.5, -1e-12, 0.0, 0.1, 0.5] {
        let a = gev_r_largest_log_likelihood(&data, 1, 0.3, 1.1, xi).unwrap();
        let b = gev_log_likelihood(&data, 0.3, 1.1, xi).unwrap();
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[test]
fn r_largest_is_sum_of_density_terms() {
    // Route P: block value = sum of ln pdf(x_j) - ln cdf(x_j) over the block, plus ln cdf(x_r),
    // where ln cdf = -exp(-L); here ln pdf of the seed's gev_ln_pdf.
    let (loc, scale, xi) = (0.3, 1.1, 0.1);
    let block = [2.0, 1.2, 0.5];
    let mut expect = 0.0;
    for &x in &block {
        let z: f64 = (x - loc) / scale;
        let l = libm::log1p(xi * z) / xi;
        expect += gev_ln_pdf(x, loc, scale, xi).unwrap() + (-l).exp();
    }
    let z: f64 = (0.5 - loc) / scale;
    expect -= (-(libm::log1p(xi * z) / xi)).exp();
    let got = gev_r_largest_log_likelihood(&block, 3, loc, scale, xi).unwrap();
    assert!((got - expect).abs() < 1e-12, "{got} {expect}");
}

#[test]
fn point_process_is_shift_invariant() {
    let data: [f64; 4] = [1.5, 2.0, 1.1, 1.8];
    for xi in [-0.5, 0.0, 0.3] {
        let a = point_process_log_likelihood(&data, 1.0, 3.0, 0.5, 1.2, xi).unwrap();
        let shifted: Vec<f64> = data.iter().map(|x| x + 8.0).collect();
        let b = point_process_log_likelihood(&shifted, 9.0, 3.0, 8.5, 1.2, xi).unwrap();
        assert!((a - b).abs() < 1e-12 * a.abs().max(1.0), "{a} {b}");
    }
}

#[test]
fn input_boundaries() {
    let bad = |r: Result<f64, Error>, name: &str| {
        assert!(
            matches!(r, Err(Error::InvalidInput { name: n, .. }) if n == name),
            "{r:?}"
        );
    };
    bad(gev_r_largest_log_likelihood(&[1.0], 0, 0.0, 1.0, 0.0), "r");
    bad(
        gev_r_largest_log_likelihood(&[2.0, 1.0, 0.0], 2, 0.0, 1.0, 0.0),
        "r",
    );
    bad(
        gev_r_largest_log_likelihood(&[0.0, 1.0], 2, 0.0, 1.0, 0.0),
        "data",
    );
    bad(
        point_process_log_likelihood(&[0.5], 0.5, 1.0, 0.0, 1.0, 0.0),
        "data",
    );
    bad(
        point_process_log_likelihood(&[1.0], 0.5, 0.0, 0.0, 1.0, 0.0),
        "blocks",
    );
    assert_eq!(
        point_process_log_likelihood::<f64>(&[], 0.0, 2.0, 0.0, 1.0, 0.0).unwrap(),
        -2.0
    );
}
