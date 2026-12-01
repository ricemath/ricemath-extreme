//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept test feeds the helper the fixture values themselves (no function of the crate), so
//! it proves that the bounds of the fixtures hold for exact data, for every function of the
//! plan. The textbook tests prove that the stable forms of `PLAN.md` design point C5 are
//! needed: the forms that divide by a small shape fail the fixture rows.

mod common;

use std::collections::HashMap;

use common::Out;
use ricemath_extreme::gev::{gev_cdf, gev_quantile};
use ricemath_extreme::moments::gev_mean;
use ricemath_extreme::sample::sample_l_moments;
use ricemath_extreme::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("gev_cdf", |_, a| {
        gev_cdf(a[0], a[1], a[2], a[3]).map(|v| Out::Value(v * (1.0 + 1e-12)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("gev_quantile", |_, a| {
        gev_quantile(a[0], a[1], a[2], a[3]).map(|v| Out::Value(v * (1.0 + 1e-5)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("gev_cdf", |_, a| {
        gev_cdf(a[0], a[1], a[2], a[3])
            .map(Out::Value)
            .map_err(|_| Error::InvalidInput {
                name: "q",
                reason: "test",
            })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_field() {
    common::replay::<f64, _>("sample_l_moments", |d, _| {
        sample_l_moments(d).map(|m| Out::Value(m.l1))
    });
}

/// The textbook GEV distribution function `exp(-(1 + xi z)^(-1/xi))` loses its digits at
/// `xi = 1e-12`.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_gev_cdf() {
    common::replay::<f64, _>("gev_cdf", |_, a| {
        let (x, loc, scale, k) = (a[0], a[1], a[2], a[3]);
        let exact = gev_cdf(x, loc, scale, k)?;
        let s = 1.0 + k * (x - loc) / scale;
        if k == 0.0 || s <= 0.0 {
            return Ok(Out::Value(exact));
        }
        Ok(Out::Value((-s.powf(-1.0 / k)).exp()))
    });
}

/// The textbook GEV mean `loc + scale (Gamma(1 - xi) - 1) / xi` with libm's gamma function
/// cancels for a small shape.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_gev_mean() {
    common::replay::<f64, _>("gev_mean", |_, a| {
        let (loc, scale, k) = (a[0], a[1], a[2]);
        let exact = gev_mean(loc, scale, k)?;
        if k == 0.0 {
            return Ok(Out::Value(exact));
        }
        Ok(Out::Value(loc + scale * (libm::tgamma(1.0 - k) - 1.0) / k))
    });
}

type Key = (String, Vec<u64>);

const NAMES: [&str; 10] = [
    "x",
    "p",
    "loc",
    "scale",
    "shape",
    "period",
    "rate",
    "threshold",
    "level",
    "data",
];

/// The bits of the arguments of a row; every NaN (an input NaN or a missing argument) has the
/// same key.
fn bits<T: Float>(args: [T; 5]) -> Vec<u64> {
    args.iter()
        .map(|v| {
            if v.is_nan() {
                u64::MAX
            } else {
                v.to_f64().to_bits()
            }
        })
        .collect()
}

/// The fixture result of each row without data, by (function, bits of the arguments).
fn oracle<T: Float>() -> HashMap<Key, (String, f64)> {
    common::load::<T>()
        .into_iter()
        .filter(|r| r.variant == "-")
        .map(|r| {
            let mut args = [T::NAN; 5];
            for (slot, &v) in args.iter_mut().zip(&r.args) {
                *slot = T::from_f64(v);
            }
            let key = (r.function, bits(args));
            (key, (r.error, r.o))
        })
        .collect()
}

fn feed<T: Float>(function: &str, map: &HashMap<Key, (String, f64)>) -> (usize, usize) {
    common::replay::<T, _>(function, |_, a| {
        match map.get(&(function.to_string(), bits(a))) {
            Some((e, o)) if e == "-" => Ok(Out::Value(T::from_f64(*o))),
            Some((e, _)) if e == "NoValue" => Err(Error::NoValue { reason: "fixture" }),
            Some((e, _)) => {
                let want = e.strip_prefix("InvalidInput:").unwrap_or_default();
                let name = NAMES.iter().find(|&&n| n == want).copied().unwrap_or("?");
                Err(Error::InvalidInput {
                    name,
                    reason: "fixture",
                })
            }
            None => Err(Error::NoConvergence { reason: "no row" }),
        }
    })
    .counts()
}

/// The functions without data (one row per argument tuple, variant `-`).
const SCALAR: [&str; 17] = [
    "gev_pdf",
    "gev_ln_pdf",
    "gev_cdf",
    "gev_sf",
    "gev_quantile",
    "gpd_pdf",
    "gpd_ln_pdf",
    "gpd_cdf",
    "gpd_sf",
    "gpd_quantile",
    "gev_return_level",
    "gpd_return_level",
    "gev_mean",
    "gev_variance",
    "gpd_mean",
    "gpd_variance",
    "gpd_mean_excess",
];

/// The fixture values pass the replay checks of every function without data (route O with
/// the error 0, route X within its stated distance, every error row). The functions with
/// data or fields are checked by the replay of the seed and by the rows that write them.
#[test]
fn the_oracle_passes_its_own_bounds() {
    let map64 = oracle::<f64>();
    let map32 = oracle::<f32>();
    for f in SCALAR {
        assert!(feed::<f64>(f, &map64).0 > 0, "{f}");
        assert!(feed::<f32>(f, &map32).0 > 0, "{f}");
    }
}
