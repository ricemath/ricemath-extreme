//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_extreme::likelihood::gev_log_likelihood as gev_ll;
use ricemath_extreme::return_level::gev_return_period;
use ricemath_extreme::threshold::mean_excess as mean_excess_of;
use ricemath_extreme::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0e-300),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Shapes away from zero, where the series and the closed form meet.
const SHAPE: (f64, f64) = (-0.35, 0.35);

#[test]
fn gev_quantile_and_cdf_are_inverse_functions() {
    law(
        1,
        [(0.001, 0.999), (-50.0, 50.0), (0.5, 20.0), SHAPE],
        |[p, l, s, k]| {
            let x = gev_quantile(p, l, s, k).unwrap();
            close("cdf(quantile(p))", gev_cdf(x, l, s, k).unwrap(), p, 1e-9);
        },
    );
}

#[test]
fn gpd_quantile_and_cdf_are_inverse_functions() {
    law(
        2,
        [(0.001, 0.999), (-50.0, 50.0), (0.5, 20.0), SHAPE],
        |[p, l, s, k]| {
            let x = gpd_quantile(p, l, s, k).unwrap();
            close("cdf(quantile(p))", gpd_cdf(x, l, s, k).unwrap(), p, 1e-9);
        },
    );
}

#[test]
fn cdf_and_survival_function_add_to_one() {
    law(
        3,
        [(0.01, 0.99), (-50.0, 50.0), (0.5, 20.0), SHAPE],
        |[p, l, s, k]| {
            let x = gev_quantile(p, l, s, k).unwrap();
            let sum = gev_cdf(x, l, s, k).unwrap() + gev_sf(x, l, s, k).unwrap();
            close("gev cdf + sf", sum, 1.0, 1e-12);
            let y = gpd_quantile(p, l, s, k).unwrap();
            let sum = gpd_cdf(y, l, s, k).unwrap() + gpd_sf(y, l, s, k).unwrap();
            close("gpd cdf + sf", sum, 1.0, 1e-12);
        },
    );
}

#[test]
fn density_is_the_exponential_of_the_log_density() {
    law(
        4,
        [(0.01, 0.99), (-50.0, 50.0), (0.5, 20.0), SHAPE],
        |[p, l, s, k]| {
            let x = gev_quantile(p, l, s, k).unwrap();
            let pdf = gev_pdf(x, l, s, k).unwrap();
            close("gev pdf", gev_ln_pdf(x, l, s, k).unwrap().exp(), pdf, 1e-9);
            let y = gpd_quantile(p, l, s, k).unwrap();
            let pdf = gpd_pdf(y, l, s, k).unwrap();
            close("gpd pdf", gpd_ln_pdf(y, l, s, k).unwrap().exp(), pdf, 1e-9);
        },
    );
}

#[test]
fn moments_obey_the_location_and_scale_laws() {
    law(
        5,
        [
            (-50.0, 50.0),
            (0.5, 20.0),
            (-0.2, 0.2),
            (0.5, 4.0),
            (-30.0, 30.0),
        ],
        |[l, s, k, a, c]| {
            let m = gev_mean(l, s, k).unwrap();
            close(
                "mean(a*scale)",
                gev_mean(l, a * s, k).unwrap() - l,
                a * (m - l),
                1e-9,
            );
            close("mean(shift)", gev_mean(l + c, s, k).unwrap() - c, m, 1e-9);
            let v = gev_variance(l, s, k).unwrap();
            close(
                "variance(shift)",
                gev_variance(l + c, s, k).unwrap(),
                v,
                1e-12,
            );
            close(
                "variance(scale)",
                gev_variance(l, a * s, k).unwrap(),
                a * a * v,
                1e-12,
            );
            let v = gpd_variance(l, s, k).unwrap();
            close(
                "gpd variance(scale)",
                gpd_variance(l, a * s, k).unwrap(),
                a * a * v,
                1e-12,
            );
            let m = gpd_mean(l, s, k).unwrap();
            close(
                "gpd mean(shift)",
                gpd_mean(l + c, s, k).unwrap() - c,
                m,
                1e-9,
            );
        },
    );
}

#[test]
fn l_moments_obey_the_location_and_scale_laws() {
    law(
        6,
        [
            (-50.0, 50.0),
            (0.5, 20.0),
            (-0.3, 0.3),
            (0.5, 4.0),
            (-30.0, 30.0),
        ],
        |[l, s, k, a, c]| {
            let base = gev_l_moments(l, s, k).unwrap();
            let moved = gev_l_moments(l + c, a * s, k).unwrap();
            close(
                "l1",
                moved.l1,
                base.l1 + c + (a - 1.0) * (base.l1 - l),
                1e-9,
            );
            close("l2", moved.l2, a * base.l2, 1e-9);
            close("t3", moved.t3, base.t3, 1e-9);
            let base = gpd_l_moments(l, s, k).unwrap();
            let moved = gpd_l_moments(l, a * s, k).unwrap();
            close("gpd l2", moved.l2, a * base.l2, 1e-9);
            close("gpd t3", moved.t3, base.t3, 1e-9);
        },
    );
}

#[test]
fn return_level_is_the_quantile_and_return_period_is_its_inverse() {
    law(
        7,
        [(2.0, 500.0), (-50.0, 50.0), (0.5, 20.0), SHAPE],
        |[period, l, s, k]| {
            let level = gev_return_level(period, l, s, k).unwrap();
            let q = gev_quantile(1.0 - 1.0 / period, l, s, k).unwrap();
            close("level", level, q, 1e-9);
            let back = gev_return_period(level, l, s, k).unwrap();
            close("period", back, period, 1e-6);
        },
    );
}

#[test]
fn sample_l_moments_obey_the_location_and_scale_laws() {
    law(
        8,
        [(0.5, 4.0), (-30.0, 30.0), (0.0, 1.0)],
        |[a, c, seed]| {
            let mut random = Random(seed.to_bits() | 1);
            let mut data: Vec<f64> = (0..25).map(|_| random.number(0.0, 10.0)).collect();
            data.sort_by(f64::total_cmp);
            let moved: Vec<f64> = data.iter().map(|x| a * x + c).collect();
            let base = sample_l_moments(&data).unwrap();
            let got = sample_l_moments(&moved).unwrap();
            close("l1", got.l1, a * base.l1 + c, 1e-9);
            close("l2", got.l2, a * base.l2, 1e-9);
            close("t3", got.t3, base.t3, 1e-8);
        },
    );
}

#[test]
fn log_likelihood_is_the_sum_of_the_log_densities() {
    law(9, [(0.5, 20.0), (-0.3, 0.3), (-20.0, 20.0)], |[s, k, l]| {
        let data: Vec<f64> = (1..=9)
            .map(|i| gev_quantile(f64::from(i) / 10.0, l, s, k).unwrap())
            .collect();
        let sum: f64 = data.iter().map(|&x| gev_ln_pdf(x, l, s, k).unwrap()).sum();
        close(
            "log-likelihood",
            gev_ll(&data, l, s, k).unwrap(),
            sum,
            1e-11,
        );
    });
}

#[test]
fn mean_excess_is_shift_invariant_and_gpd_mean_excess_is_linear_in_the_level() {
    law(
        10,
        [(-30.0, 30.0), (0.5, 20.0), (0.0, 0.4), (0.0, 5.0)],
        |[c, s, k, step]| {
            let data: Vec<f64> = (1..=20).map(|i| f64::from(i) * 0.7).collect();
            let moved: Vec<f64> = data.iter().map(|x| x + c).collect();
            let base = mean_excess_of(&data, 5.0).unwrap();
            close(
                "mean excess",
                mean_excess_of(&moved, 5.0 + c).unwrap(),
                base,
                1e-9,
            );
            let e0 = gpd_mean_excess(1.0, 1.0, s, k).unwrap();
            let e1 = gpd_mean_excess(1.0 + step, 1.0, s, k).unwrap();
            close("gpd mean excess slope", e1 - e0, k * step / (1.0 - k), 1e-6);
        },
    );
}
