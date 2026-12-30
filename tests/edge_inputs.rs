//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_extreme::gpd_mle::{gpd_profile_log_likelihood, gpd_shape_profile_interval};
use ricemath_extreme::likelihood::{
    gev_observed_information, gev_r_largest_log_likelihood, gev_score, gpd_observed_information,
    gpd_score, point_process_log_likelihood,
};
use ricemath_extreme::lmoments::{gev_l_kurtosis, gpd_l_kurtosis};
use ricemath_extreme::return_level::{
    gev_return_level_gradient, gev_return_level_interval, gev_return_level_variance,
    gev_return_period, gpd_return_level_gradient, gpd_return_level_interval,
    gpd_return_level_variance, gpd_return_period,
};
use ricemath_extreme::threshold::{
    hill_estimator, intervals_extremal_index, moment_estimator, pickands_estimator,
    runs_cluster_count, runs_extremal_index,
};
use ricemath_extreme::*;
use std::panic::catch_unwind;

// not here: batch_kernel: gives the name of the kernel as a text; it has no number argument.
// not here: force_scalar_kernel: switches the kernel; it has no number argument and gives no value.
// not here: error_kind: C-header function that reads an error value; it has no number argument.
// not here: error_kind_name: C-header function that gives a text; it has no number argument.
// not here: note_text: C-header function that gives a text; it has no number argument.
// not here: version: C-header function that gives a text; it has no number argument.

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Whole numbers for the arguments of type `usize`.
const WHOLE: [usize; 5] = [0, 1, 2, usize::MAX - 1, usize::MAX];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// Puts the whole numbers in the argument of type `usize` while the other arguments are good.
fn whole<R: Debug, E: Debug>(name: &str, call: impl Fn(usize) -> Result<R, E>) {
    for n in WHOLE {
        let result = catch_unwind(AssertUnwindSafe(|| call(n)));
        let result = result.unwrap_or_else(|_| panic!("panic in {name}({n})"));
        if let Ok(value) = result {
            let text = format!("{value:?}");
            assert!(!text.contains("NaN"), "{name}({n}) gave {text}");
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A sample of the right size for the fits; the first three values come from the arguments.
macro_rules! sample {
    ($a:expr, $b:expr, $c:expr) => {
        [$a, $b, $c, 3.4, 3.9, 4.4, 5.0, 5.8, 6.9, 8.6, 11.5, 16.0]
    };
}

#[test]
fn distributions() {
    sweeps! {
        gev_pdf(x = 3.0, l = 1.0, s = 2.0, k = 0.1) => gev_pdf(x, l, s, k);
        gev_ln_pdf(x = 3.0, l = 1.0, s = 2.0, k = 0.1) => gev_ln_pdf(x, l, s, k);
        gev_cdf(x = 3.0, l = 1.0, s = 2.0, k = 0.1) => gev_cdf(x, l, s, k);
        gev_sf(x = 3.0, l = 1.0, s = 2.0, k = 0.1) => gev_sf(x, l, s, k);
        gev_quantile(p = 0.5, l = 1.0, s = 2.0, k = 0.1) => gev_quantile(p, l, s, k);
        gpd_pdf(x = 3.0, l = 1.0, s = 2.0, k = 0.1) => gpd_pdf(x, l, s, k);
        gpd_ln_pdf(x = 3.0, l = 1.0, s = 2.0, k = 0.1) => gpd_ln_pdf(x, l, s, k);
        gpd_cdf(x = 3.0, l = 1.0, s = 2.0, k = 0.1) => gpd_cdf(x, l, s, k);
        gpd_sf(x = 3.0, l = 1.0, s = 2.0, k = 0.1) => gpd_sf(x, l, s, k);
        gpd_quantile(p = 0.5, l = 1.0, s = 2.0, k = 0.1) => gpd_quantile(p, l, s, k);
    }
}

#[test]
fn moments() {
    sweeps! {
        gev_mean(l = 1.0, s = 2.0, k = 0.1) => gev_mean(l, s, k);
        gev_variance(l = 1.0, s = 2.0, k = 0.1) => gev_variance(l, s, k);
        gpd_mean(l = 1.0, s = 2.0, k = 0.1) => gpd_mean(l, s, k);
        gpd_variance(l = 1.0, s = 2.0, k = 0.1) => gpd_variance(l, s, k);
        gev_l_moments(l = 1.0, s = 2.0, k = 0.1) => gev_l_moments(l, s, k);
        gpd_l_moments(l = 1.0, s = 2.0, k = 0.1) => gpd_l_moments(l, s, k);
        gev_l_kurtosis(k = 0.1) => gev_l_kurtosis(k);
        gpd_l_kurtosis(k = 0.1) => gpd_l_kurtosis(k);
    }
}

#[test]
fn fits_and_samples() {
    sweeps! {
        sample_l_moments(a = 2.0, b = 2.5, c = 3.1) => sample_l_moments(&sample!(a, b, c));
        gev_fit_pwm(a = 2.0, b = 2.5, c = 3.1) => gev_fit_pwm(&sample!(a, b, c));
        gpd_fit_pwm(a = 2.0, b = 2.5, t = 1.0) => gpd_fit_pwm(&sample!(a, b, 3.1), t);
        gev_fit_mle(a = 2.0, b = 2.5, c = 3.1) => gev_fit_mle(&sample!(a, b, c));
        gpd_fit_mle(a = 2.0, b = 2.5, t = 1.0) => gpd_fit_mle(&sample!(a, b, 3.1), t);
        gpd_profile_log_likelihood(a = 2.0, t = 1.0, k = 0.1) =>
            gpd_profile_log_likelihood(&sample!(a, 2.5, 3.1), t, k);
        gpd_shape_profile_interval(a = 2.0, t = 1.0, c = 1.92) =>
            gpd_shape_profile_interval(&sample!(a, 2.5, 3.1), t, c);
    }
}

#[test]
fn likelihoods() {
    sweeps! {
        gev_log_likelihood(a = 2.0, l = 5.0, s = 2.0, k = 0.1) =>
            gev_log_likelihood(&sample!(a, 2.5, 3.1), l, s, k);
        gpd_log_likelihood(a = 2.0, t = 1.0, s = 2.0, k = 0.1) =>
            gpd_log_likelihood(&sample!(a, 2.5, 3.1), t, s, k);
        point_process_log_likelihood(a = 2.0, t = 1.0, m = 10.0, l = 5.0, s = 2.0, k = 0.1) =>
            point_process_log_likelihood(&sample!(a, 2.5, 3.1), t, m, l, s, k);
        gev_score(a = 2.0, l = 5.0, s = 2.0, k = 0.1) => gev_score(&sample!(a, 2.5, 3.1), l, s, k);
        gev_observed_information(a = 2.0, l = 5.0, s = 2.0, k = 0.1) =>
            gev_observed_information(&sample!(a, 2.5, 3.1), l, s, k);
        gpd_score(a = 2.0, t = 1.0, s = 2.0, k = 0.1) => gpd_score(&sample!(a, 2.5, 3.1), t, s, k);
        gpd_observed_information(a = 2.0, t = 1.0, s = 2.0, k = 0.1) =>
            gpd_observed_information(&sample!(a, 2.5, 3.1), t, s, k);
    }
    whole("gev_r_largest_log_likelihood", |r| {
        let rows: [f64; 12] = sample!(2.0, 2.5, 3.1);
        gev_r_largest_log_likelihood(&rows, r, 5.0, 2.0, 0.1)
    });
    sweeps! {
        gev_r_largest_log_likelihood(a = 2.0, l = 5.0, s = 2.0, k = 0.1) =>
            gev_r_largest_log_likelihood(&sample!(a, 2.5, 3.1), 1, l, s, k);
    }
}

fn cov(a: f64, b: f64) -> [[f64; 3]; 3] {
    [[a, b, 0.0], [b, a, 0.0], [0.0, 0.0, a]]
}

#[test]
fn return_levels() {
    sweeps! {
        gev_return_level(p = 50.0, l = 1.0, s = 2.0, k = 0.1) => gev_return_level(p, l, s, k);
        gpd_return_level(p = 50.0, r = 0.5, t = 1.0, s = 2.0, k = 0.1) => gpd_return_level(p, r, t, s, k);
        gev_return_level_gradient(p = 50.0, l = 1.0, s = 2.0, k = 0.1) =>
            gev_return_level_gradient(p, l, s, k);
        gpd_return_level_gradient(p = 50.0, r = 0.5, t = 1.0, s = 2.0, k = 0.1) =>
            gpd_return_level_gradient(p, r, t, s, k);
        gev_return_level_variance(p = 50.0, l = 1.0, s = 2.0, k = 0.1, c = 0.5, d = 0.1) =>
            gev_return_level_variance(p, l, s, k, &cov(c, d));
        gpd_return_level_variance(p = 50.0, r = 0.5, t = 1.0, s = 2.0, k = 0.1, c = 0.5, d = 0.1) =>
            gpd_return_level_variance(p, r, t, s, k, &cov(c, d));
        gev_return_period(x = 6.0, l = 1.0, s = 2.0, k = 0.1) => gev_return_period(x, l, s, k);
        gpd_return_period(x = 6.0, r = 0.5, t = 1.0, s = 2.0, k = 0.1) => gpd_return_period(x, r, t, s, k);
        gev_return_level_interval(p = 50.0, l = 1.0, s = 2.0, k = 0.1, c = 0.5, z = 1.96) =>
            gev_return_level_interval(p, l, s, k, &cov(c, 0.1), z);
        gpd_return_level_interval(p = 50.0, r = 0.5, t = 1.0, s = 2.0, k = 0.1, c = 0.5, z = 1.96) =>
            gpd_return_level_interval(p, r, t, s, k, &cov(c, 0.1), z);
    }
}

#[test]
fn thresholds() {
    sweeps! {
        mean_excess(a = 2.0, t = 1.0) => mean_excess(&sample!(a, 2.5, 3.1), t);
        gpd_mean_excess(x = 3.0, t = 1.0, s = 2.0, k = 0.1) => gpd_mean_excess(x, t, s, k);
        runs_cluster_count(a = 2.0, t = 4.0) => runs_cluster_count(&sample!(a, 2.5, 3.1), t, 2);
        runs_extremal_index(a = 2.0, t = 4.0) => runs_extremal_index(&sample!(a, 2.5, 3.1), t, 2);
        intervals_extremal_index(a = 2.0, t = 4.0) =>
            intervals_extremal_index(&sample!(a, 2.5, 3.1), t);
        hill_estimator(a = 2.0, b = 2.5) => hill_estimator(&sample!(a, b, 3.1), 4);
        moment_estimator(a = 2.0, b = 2.5) => moment_estimator(&sample!(a, b, 3.1), 4);
        pickands_estimator(a = 2.0, b = 2.5) => pickands_estimator(&sample!(a, b, 3.1), 2);
    }
    let data: [f64; 12] = sample!(2.0, 2.5, 3.1);
    whole("runs_cluster_count", |n| runs_cluster_count(&data, 4.0, n));
    whole("runs_extremal_index", |n| {
        runs_extremal_index(&data, 4.0, n)
    });
    whole("hill_estimator", |n| hill_estimator(&data, n));
    whole("moment_estimator", |n| moment_estimator(&data, n));
    whole("pickands_estimator", |n| pickands_estimator(&data, n));
}

#[test]
fn empty_and_short_lists() {
    let none: [f64; 0] = [];
    let one = [1.0_f64];
    let two = [1.0_f64, 2.0];
    for data in [&none[..], &one[..], &two[..]] {
        let n = data.len();
        let call = |name: &str, f: &dyn Fn() -> Result<(), Error>| {
            let r = catch_unwind(AssertUnwindSafe(f));
            assert!(r.is_ok(), "panic in {name} with {n} values");
        };
        call("sample_l_moments", &|| sample_l_moments(data).map(drop));
        call("gev_fit_pwm", &|| gev_fit_pwm(data).map(drop));
        call("gpd_fit_pwm", &|| gpd_fit_pwm(data, 0.0).map(drop));
        call("gev_fit_mle", &|| gev_fit_mle(data).map(drop));
        call("gpd_fit_mle", &|| gpd_fit_mle(data, 0.0).map(drop));
        call("gpd_profile_log_likelihood", &|| {
            gpd_profile_log_likelihood(data, 0.0, 0.1).map(drop)
        });
        call("gpd_shape_profile_interval", &|| {
            gpd_shape_profile_interval(data, 0.0, 1.9).map(drop)
        });
        call("gev_log_likelihood", &|| {
            gev_log_likelihood(data, 1.0, 1.0, 0.1).map(drop)
        });
        call("gpd_log_likelihood", &|| {
            gpd_log_likelihood(data, 0.0, 1.0, 0.1).map(drop)
        });
        call("gev_r_largest_log_likelihood", &|| {
            gev_r_largest_log_likelihood(data, 1, 1.0, 1.0, 0.1).map(drop)
        });
        call("point_process_log_likelihood", &|| {
            point_process_log_likelihood(data, 0.0, 1.0, 1.0, 1.0, 0.1).map(drop)
        });
        call("gev_score", &|| gev_score(data, 1.0, 1.0, 0.1).map(drop));
        call("gev_observed_information", &|| {
            gev_observed_information(data, 1.0, 1.0, 0.1).map(drop)
        });
        call("gpd_score", &|| gpd_score(data, 0.0, 1.0, 0.1).map(drop));
        call("gpd_observed_information", &|| {
            gpd_observed_information(data, 0.0, 1.0, 0.1).map(drop)
        });
        call("mean_excess", &|| mean_excess(data, 0.0).map(drop));
        call("runs_cluster_count", &|| {
            runs_cluster_count(data, 0.0, 1).map(drop)
        });
        call("runs_extremal_index", &|| {
            runs_extremal_index(data, 0.0, 1).map(drop)
        });
        call("intervals_extremal_index", &|| {
            intervals_extremal_index(data, 0.0).map(drop)
        });
        call("hill_estimator", &|| hill_estimator(data, 1).map(drop));
        call("moment_estimator", &|| moment_estimator(data, 1).map(drop));
        call("pickands_estimator", &|| {
            pickands_estimator(data, 1).map(drop)
        });
    }
}
