//! One numeric check for each group of functions that the register closes by a derivation or a
//! definition: the value of the printed formula (plain f64 and `libm::tgamma`, no code of the
//! crate) against the crate, or the starting equation by central differences.

use libm::tgamma;
use ricemath_extreme::likelihood::{
    gev_log_likelihood, gev_r_largest_log_likelihood, gev_score, gpd_log_likelihood, gpd_score,
    point_process_log_likelihood,
};
use ricemath_extreme::lmoments::{gev_l_kurtosis, gev_l_moments, gpd_l_kurtosis, gpd_l_moments};
use ricemath_extreme::moments::{gev_mean, gev_variance, gpd_mean, gpd_variance};
use ricemath_extreme::return_level::{
    gev_return_level, gev_return_level_gradient, gev_return_level_variance, gev_return_period,
    gpd_return_level, gpd_return_level_gradient,
};
use ricemath_extreme::sample::sample_l_moments;
use ricemath_extreme::threshold::{
    gpd_mean_excess, hill_estimator, runs_cluster_count, runs_extremal_index,
};

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} vs {b}");
}

#[test]
fn moments_from_gamma_formulas() {
    let (loc, scale, xi) = (1.0_f64, 2.0, 0.2);
    let g1 = tgamma(1.0 - xi);
    let g2 = tgamma(1.0 - 2.0 * xi);
    close(
        gev_mean(loc, scale, xi).unwrap(),
        loc + scale * (g1 - 1.0) / xi,
        1e-12,
    );
    close(
        gev_variance(loc, scale, xi).unwrap(),
        scale * scale * (g2 - g1 * g1) / (xi * xi),
        1e-11,
    );
    close(
        gpd_mean(loc, scale, xi).unwrap(),
        loc + scale / (1.0 - xi),
        1e-14,
    );
    close(
        gpd_variance(loc, scale, xi).unwrap(),
        (scale / (1.0 - xi)).powi(2) / (1.0 - 2.0 * xi),
        1e-14,
    );
    // Gumbel limit: pi^2/6 scale^2, mean loc + EULER scale.
    close(
        gev_variance(0.0_f64, 1.0, 0.0).unwrap(),
        core::f64::consts::PI.powi(2) / 6.0,
        1e-14,
    );
    close(
        gev_mean(0.0_f64, 1.0, 0.0).unwrap(),
        0.577_215_664_901_532_9,
        1e-14,
    );
    // Mean excess: scale + xi (t - loc) over (1 - xi).
    close(
        gpd_mean_excess(3.0_f64, 1.0, 2.0, xi).unwrap(),
        (scale + xi * 2.0) / (1.0 - xi),
        1e-14,
    );
}

#[test]
fn l_moments_from_closed_forms() {
    let (loc, scale, xi) = (1.0_f64, 2.0, 0.2);
    let g = tgamma(1.0 - xi);
    let lm = gev_l_moments(loc, scale, xi).unwrap();
    close(lm.l2, scale * g * (2f64.powf(xi) - 1.0) / xi, 1e-12);
    close(
        lm.t3,
        2.0 * (3f64.powf(xi) - 1.0) / (2f64.powf(xi) - 1.0) - 3.0,
        1e-12,
    );
    let t4 = (5.0 * (4f64.powf(xi) - 1.0) - 10.0 * (3f64.powf(xi) - 1.0)
        + 6.0 * (2f64.powf(xi) - 1.0))
        / (2f64.powf(xi) - 1.0);
    close(gev_l_kurtosis(xi).unwrap(), t4, 1e-11);
    let pm = gpd_l_moments(loc, scale, xi).unwrap();
    close(pm.l2, scale / ((1.0 - xi) * (2.0 - xi)), 1e-14);
    close(pm.t3, (1.0 + xi) / (3.0 - xi), 1e-14);
    close(
        gpd_l_kurtosis(xi).unwrap(),
        (1.0 + xi) * (2.0 + xi) / ((3.0 - xi) * (4.0 - xi)),
        1e-14,
    );
}

#[test]
fn sample_weights_are_the_unbiased_ones() {
    let x = [1.0_f64, 2.0, 4.0, 7.0, 11.0];
    let n = 5.0;
    let b0: f64 = x.iter().sum::<f64>() / n;
    let b1: f64 = x
        .iter()
        .enumerate()
        .map(|(i, v)| f64::from(u8::try_from(i).unwrap()) / (n - 1.0) * v)
        .sum::<f64>()
        / n;
    let l = sample_l_moments(&x).unwrap();
    close(l.l1, b0, 1e-14);
    close(l.l2, 2.0 * b1 - b0, 1e-14);
}

#[test]
fn return_level_formulas() {
    let (loc, scale, xi, t) = (1.0_f64, 2.0, 0.1, 100.0);
    let y = -(1.0_f64 - 1.0 / t).ln();
    let want = loc + scale * (y.powf(-xi) - 1.0) / xi;
    close(gev_return_level(t, loc, scale, xi).unwrap(), want, 1e-12);
    close(gev_return_period(want, loc, scale, xi).unwrap(), t, 1e-9);
    let (m, p) = (50.0_f64, 0.2);
    close(
        gpd_return_level(m, p, 3.0, scale, xi).unwrap(),
        3.0 + scale * ((m * p).powf(xi) - 1.0) / xi,
        1e-12,
    );
}

#[test]
fn return_level_gradient_is_the_derivative() {
    let (t, loc, scale, xi, h) = (100.0_f64, 1.0, 2.0, 0.1, 1e-5);
    let g = gev_return_level_gradient(t, loc, scale, xi).unwrap();
    let f = |a: f64, b: f64, c: f64| gev_return_level(t, a, b, c).unwrap();
    close(
        g[0],
        (f(loc + h, scale, xi) - f(loc - h, scale, xi)) / (2.0 * h),
        1e-7,
    );
    close(
        g[1],
        (f(loc, scale + h, xi) - f(loc, scale - h, xi)) / (2.0 * h),
        1e-7,
    );
    close(
        g[2],
        (f(loc, scale, xi + h) - f(loc, scale, xi - h)) / (2.0 * h),
        1e-7,
    );
    let mut cov = [[0.0_f64; 3]; 3];
    cov[0][0] = 0.5;
    cov[1][1] = 0.25;
    cov[2][2] = 0.01;
    let v = gev_return_level_variance(t, loc, scale, xi, &cov).unwrap();
    close(
        v,
        0.5 * g[0] * g[0] + 0.25 * g[1] * g[1] + 0.01 * g[2] * g[2],
        1e-12,
    );
    let (m, p, thr) = (50.0_f64, 0.2, 3.0);
    let q = gpd_return_level_gradient(m, p, thr, scale, xi).unwrap();
    let k = |a: f64, b: f64, c: f64| gpd_return_level(m, a, thr, b, c).unwrap();
    close(
        q[0],
        (k(p + h, scale, xi) - k(p - h, scale, xi)) / (2.0 * h),
        1e-7,
    );
    close(
        q[1],
        (k(p, scale + h, xi) - k(p, scale - h, xi)) / (2.0 * h),
        1e-7,
    );
    close(
        q[2],
        (k(p, scale, xi + h) - k(p, scale, xi - h)) / (2.0 * h),
        1e-7,
    );
}

#[test]
fn likelihood_scores_and_point_process() {
    let data = [0.3_f64, 1.1, 0.7, 2.4];
    let (loc, scale, xi, h) = (0.5_f64, 1.2, 0.15, 1e-6);
    let s = gev_score(&data, loc, scale, xi).unwrap();
    let l = |a: f64, b: f64, c: f64| gev_log_likelihood(&data, a, b, c).unwrap();
    close(
        s[0],
        (l(loc + h, scale, xi) - l(loc - h, scale, xi)) / (2.0 * h),
        1e-6,
    );
    close(
        s[1],
        (l(loc, scale + h, xi) - l(loc, scale - h, xi)) / (2.0 * h),
        1e-6,
    );
    close(
        s[2],
        (l(loc, scale, xi + h) - l(loc, scale, xi - h)) / (2.0 * h),
        1e-6,
    );
    let exc = [0.3_f64, 1.1, 2.4];
    let (thr, sc) = (0.0_f64, 0.9);
    let gs = gpd_score(&exc, thr, sc, xi).unwrap();
    let gl = |b: f64, c: f64| gpd_log_likelihood(&exc, thr, b, c).unwrap();
    close(gs[0], (gl(sc + h, xi) - gl(sc - h, xi)) / (2.0 * h), 1e-6);
    close(gs[1], (gl(sc, xi + h) - gl(sc, xi - h)) / (2.0 * h), 1e-6);
    // r = 1 gives the GEV density.
    close(
        gev_r_largest_log_likelihood(&data, 1, loc, scale, xi).unwrap(),
        gev_log_likelihood(&data, loc, scale, xi).unwrap(),
        1e-12,
    );
    // Point process: -n L(u) + sum ln(-L'(x_i)), L(x) = (1 + xi z)^(-1/xi).
    let (u, blocks) = (0.4_f64, 3.0);
    let big = |x: f64| (1.0 + xi * (x - loc) / scale).powf(-1.0 / xi);
    let pts = [1.1_f64, 2.4];
    let want = -blocks * big(u)
        + pts
            .iter()
            .map(|&x| (big(x).powf(1.0 + xi) / scale).ln())
            .sum::<f64>();
    close(
        point_process_log_likelihood(&pts, u, blocks, loc, scale, xi).unwrap(),
        want,
        1e-12,
    );
}

#[test]
fn runs_and_hill_definitions() {
    let d = [2.0_f64, 0.0, 2.0, 2.0, 0.0, 0.0, 3.0];
    // run = 2: the exceedances at index 0, 2, 3 are one cluster (one quiet value), index 6 a second.
    assert_eq!(runs_cluster_count(&d, 1.0, 2).unwrap(), 2);
    assert_eq!(runs_cluster_count(&d, 1.0, 1).unwrap(), 3);
    close(runs_extremal_index(&d, 1.0, 2).unwrap(), 2.0 / 4.0, 1e-15);
    let x = [1.0_f64, 2.0, 4.0, 8.0];
    // k = 2: u = 2; mean of ln(8/2), ln(4/2).
    close(
        hill_estimator(&x, 2).unwrap(),
        f64::midpoint(4f64.ln(), 2f64.ln()),
        1e-14,
    );
}

#[test]
fn pwm_and_mle_solve_their_equations() {
    use ricemath_extreme::gpd_mle::gpd_fit_mle;
    use ricemath_extreme::pwm_fit::gpd_fit_pwm;
    // l1 = 2, b1 = 1.5, l2 = 1: shape = 2 - l1/l2 = 0, scale = l1 (1 - shape) = 2.
    let p = gpd_fit_pwm(&[0.0_f64, 1.0, 2.0, 3.0, 4.0], 0.0).unwrap();
    close(p.shape, 0.0, 1e-12);
    close(p.scale, 2.0, 1e-12);
    // At the maximum the score of gpd_log_likelihood is 0 in (scale, shape).
    let d = [0.2_f64, 0.5, 0.9, 1.4, 2.2, 3.1, 0.1, 0.7];
    let f = gpd_fit_mle(&d, 0.0).unwrap();
    let s = gpd_score(&d, 0.0, f.scale, f.shape).unwrap();
    assert!(s[0].abs() < 1e-5 && s[1].abs() < 1e-5, "{s:?}");
}
