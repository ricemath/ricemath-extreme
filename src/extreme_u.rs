//! The `_u` and `_propagate` forms of the GEV and GPD functions and of the moments.
//!
//! Each `<name>_u` takes one [`Measured`] for each real input in the order of the plain function
//! `<name>`. Each `<name>_propagate` takes arrays of values and standard deviations and an optional
//! correlation matrix, and also gives the full gradient. The value is the plain result (same bits).
//! The derivatives are the exact derivatives of the formulas of `spec/`, calculated in f64
//! (f32 forms round once at the end). Seams and limits follow `docs/uncertainty-scope.md`.

use crate::error::Error;
use crate::float::Float;
use crate::generated::consts::{EULER, ZETA};
use crate::special::{exprel, gamma_variance_ratio, ln_gamma_1p, ln_gamma_1p_ratio, log1p_ratio};
use crate::types::LMoments;
use crate::uncertain::Field;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    check_correlation,
};
use crate::{gev, gpd, lmoments, moments, return_level, threshold};

const SERIES: f64 = 0.25;

// ---------------------------------------------------------------- special derivatives

/// `d/dv` of `exprel(v)`.
fn exprel_prime(v: f64) -> f64 {
    if v.abs() < 0.5 {
        // sum_(k >= 1) k v^(k-1) / (k+1)!
        let mut c = [0.0_f64; 30];
        let mut fact = 1.0_f64;
        for (i, slot) in c.iter_mut().enumerate() {
            let k = small(i + 1);
            fact *= k + 1.0;
            *slot = k / fact;
        }
        let mut acc = 0.0;
        for slot in c.iter().rev() {
            acc = acc * v + slot;
        }
        acc
    } else {
        ((v - 1.0) * libm::exp(v) + 1.0) / (v * v)
    }
}

/// Second derivative of `exprel(v)`.
fn exprel_second(v: f64) -> f64 {
    if v.abs() < 0.5 {
        // sum_(k >= 2) k (k-1) v^(k-2) / (k+1)!
        let mut c = [0.0_f64; 30];
        let mut fact = 1.0_f64;
        for (i, slot) in c.iter_mut().enumerate() {
            let k = small(i + 2);
            fact = if i == 0 { 6.0 } else { fact * (k + 1.0) };
            *slot = k * (k - 1.0) / fact;
        }
        let mut acc = 0.0;
        for slot in c.iter().rev() {
            acc = acc * v + slot;
        }
        acc
    } else {
        (((v - 2.0) * v + 2.0) * libm::exp(v) - 2.0) / (v * v * v)
    }
}

/// `d/dxi` of `ln(1 + xi z) / xi`.
fn dl_dxi(z: f64, xi: f64) -> f64 {
    let u = xi * z;
    if u.abs() < 0.05 {
        let mut acc = 0.0;
        for k in (1..=30).rev() {
            let kf = f64::from(k);
            let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
            acc = acc * u + sign * kf / (kf + 1.0);
        }
        z * z * acc
    } else {
        (z / (1.0 + u) - z * log1p_ratio(u)) / xi
    }
}

/// The digamma function for `y > 0` (recurrence up to 20, then the asymptotic series with
/// Bernoulli numbers calculated at run time).
fn digamma(mut y: f64) -> f64 {
    let mut b = [0.0_f64; 17];
    b[0] = 1.0;
    for m in 1..b.len() {
        let (previous, rest) = b.split_at_mut(m);
        let mut s = 0.0;
        let mut binom = 1.0_f64; // C(m+1, 0)
        for (j, bj) in previous.iter().enumerate() {
            s += binom * bj;
            binom = binom * small(m + 1 - j) / small(j + 1);
        }
        if let Some(slot) = rest.first_mut() {
            *slot = -s / small(m + 1);
        }
    }
    let mut acc = 0.0;
    while y < 20.0 {
        acc -= 1.0 / y;
        y += 1.0;
    }
    let y2 = y * y;
    let mut term = 1.0;
    let mut series = 0.0;
    for (k, coefficient) in b.iter().step_by(2).enumerate().skip(1) {
        term /= y2;
        series += coefficient / small(2 * k) * term;
    }
    acc + libm::log(y) - 0.5 / y - series
}

/// `digamma(1 + x)`, `x > -1`.
fn psi_1p(x: f64) -> f64 {
    if x.abs() <= SERIES {
        let mut acc = 0.0;
        let mut even = true;
        for z in ZETA.iter().rev() {
            acc = acc * x + if even { *z } else { -*z };
            even = !even;
        }
        -EULER + x * acc
    } else {
        digamma(1.0 + x)
    }
}

/// `d/dx` of `ln_gamma_1p_ratio(x)`, `|x| <= 1/4`.
fn ln_gamma_ratio_prime(x: f64) -> f64 {
    let mut acc = 0.0;
    let mut n = 61.0_f64;
    let mut even = true;
    for z in ZETA.iter().rev() {
        n -= 1.0;
        let c = *z * (n - 1.0) / n;
        acc = acc * x + if even { c } else { -c };
        even = !even;
    }
    acc
}

/// `d/dxi` of `gamma_variance_ratio(xi)`, `|xi| <= 1/4`: the sum over `n >= 3` of
/// `zeta(n) (2^n - 2) (n - 2) xi^(n-3) / n`.
fn gamma_variance_ratio_prime(xi: f64) -> f64 {
    let mut acc = 0.0;
    for (i, zeta) in ZETA.iter().skip(1).take(58).enumerate().rev() {
        // The coefficient is zeta(n) with n = i + 3, multiplying xi^i.
        let n = small(i + 3);
        let c = zeta * (libm::ldexp(1.0, small_i32(i) + 3) - 2.0) * (n - 2.0) / n;
        acc = acc * xi + c;
    }
    acc
}

// ---------------------------------------------------------------- evaluation records

struct Seam<const N: usize> {
    input: &'static str,
    w: f64,
    wgrad: [f64; N],
    ga: [f64; N],
    gb: Option<[f64; N]>,
    step: f64,
    reason: &'static str,
}

struct Eval<const N: usize> {
    g: [f64; N],
    lim: [(f64, f64); N],
    seams: [Option<Seam<N>>; 2],
}

const NO_LIM: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);
const POS_LIM: (f64, f64) = (0.0, f64::INFINITY);

fn no_slope(name: &str) -> &'static str {
    match name {
        "x" => "the slope in x is infinite or has no single value here",
        "p" => "the slope in p is infinite at p = 0 or p = 1",
        "loc" => "the slope in loc is infinite or has no single value here",
        "scale" => "the slope in scale is infinite or has no single value here",
        _ => "the slope in shape is infinite or has no single value here",
    }
}

fn unavailable(reason: &'static str) -> UncertainError {
    UncertainError::Unavailable(Unavailable { reason })
}

fn variance_sd<const N: usize>(g: &[f64; N], sd: &[f64; N], corr: Option<&[[f64; N]; N]>) -> f64 {
    let mut var = 0.0;
    let mut rows = corr.map(|c| c.iter());
    for (i, (gi, si)) in g.iter().zip(sd).enumerate() {
        let row = rows.as_mut().and_then(Iterator::next);
        if *si == 0.0 {
            continue;
        }
        let diagonal = core::array::from_fn::<_, N, _>(|j| if i == j { 1.0 } else { 0.0 });
        for ((gj, sj), r) in g.iter().zip(sd).zip(row.unwrap_or(&diagonal)) {
            if *sj == 0.0 {
                continue;
            }
            var += gi * gj * si * sj * r;
        }
    }
    if var > 0.0 { libm::sqrt(var) } else { 0.0 }
}

/// Converts a small count (a loop index below 2^32) to f64 exactly.
fn small(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(u32::MAX))
}

/// Converts a small loop index to i32.
fn small_i32(i: usize) -> i32 {
    i32::try_from(i).unwrap_or(i32::MAX)
}

/// The warning for the first input whose 2-sigma range reaches a limit of its support.
fn near_limit<const N: usize>(
    names: &[&'static str; N],
    v: &[f64; N],
    sd: &[f64; N],
    lim: &[(f64, f64); N],
) -> Option<Warning> {
    for (((name, v), sd), lim) in names.iter().zip(v).zip(sd).zip(lim) {
        if *sd > 0.0 && (v - 2.0 * sd <= lim.0 || v + 2.0 * sd >= lim.1) {
            return Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
    }
    None
}

/// The last seam within 2 standard deviations and the number of such seams.
fn near_seams<'a, const N: usize>(
    seams: &'a [Option<Seam<N>>; 2],
    sd: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
) -> (Option<&'a Seam<N>>, usize) {
    let mut near: Option<&Seam<N>> = None;
    let mut count = 0;
    for s in seams.iter().flatten() {
        let sdw = variance_sd(&s.wgrad, sd, corr);
        if sdw > 0.0 && s.w.abs() <= 2.0 * sdw {
            near = Some(s);
            count += 1;
        }
    }
    (near, count)
}

fn run<T: Float, const N: usize>(
    names: &[&'static str; N],
    values: [T; N],
    std_devs: [T; N],
    corr: Option<&[[f64; N]; N]>,
    propagate: bool,
    plain: impl Fn([T; N]) -> Result<T, Error>,
    eval: impl Fn([f64; N]) -> Eval<N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let mut sd = [0.0_f64; N];
    for ((slot, s), name) in sd.iter_mut().zip(std_devs).zip(names) {
        if !(s.is_finite() && s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
        *slot = s.to_f64();
    }
    if let Some(c) = corr {
        check_correlation(c)?;
    }
    let value = plain(values)?;
    let v = values.map(Float::to_f64);
    let out = |std: f64, g: &[f64; N], warning: Option<Warning>| {
        let gradient = g.map(T::from_f64);
        Propagated {
            output: Uncertain {
                value,
                std_dev: T::from_f64(std),
                warning,
            },
            gradient,
        }
    };
    let all_exact = sd
        .iter()
        .all(|s| s.partial_cmp(&0.0) == Some(core::cmp::Ordering::Equal));
    let e = eval(v);
    for ((gi, sd), name) in e.g.iter().zip(sd).zip(names) {
        if !gi.is_finite() && (propagate || sd > 0.0) {
            return Err(unavailable(no_slope(name)));
        }
    }
    let g = e.g.map(|x| if x.is_finite() { x } else { 0.0 });
    if all_exact && !propagate {
        return Ok(out(0.0, &g, None));
    }
    let warning = near_limit(names, &v, &sd, &e.lim);
    let (near, count) = near_seams(&e.seams, &sd, corr);
    if count > 1 {
        return Err(unavailable("two seams are within 2 standard deviations"));
    }
    let Some(s) = near else {
        let std = variance_sd(&g, &sd, corr);
        return Ok(out(std, &g, warning));
    };
    let Some(gb) = s.gb else {
        return Err(unavailable(s.reason));
    };
    for gi in s.ga.iter().chain(gb.iter()) {
        if !gi.is_finite() {
            return Err(unavailable(s.reason));
        }
    }
    let ua = variance_sd(&s.ga, &sd, corr);
    let ub = variance_sd(&gb, &sd, corr);
    let (u, gsel) = if ub > ua { (ub, gb) } else { (ua, s.ga) };
    if !s.step.is_finite() || s.step > 0.01 * u {
        return Err(unavailable(s.reason));
    }
    let std = u + s.step;
    let mut gout = gsel;
    if u > 0.0 {
        for gi in &mut gout {
            *gi *= std / u;
        }
    }
    let warning = Some(Warning {
        kind: WarningKind::NearLimit,
        input: s.input,
    });
    Ok(out(std, &gout, warning))
}

// ---------------------------------------------------------------- GEV and GPD kernels

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Pdf,
    LnPdf,
    Cdf,
    Sf,
}

/// The gradient of the inside branch (`1 + xi z > 0`, `z >= 0` for the GPD) in the order
/// x, loc, scale, shape. `gpd` selects the formulas.
fn inside(kind: Kind, is_gpd: bool, x: f64, loc: f64, sc: f64, xi: f64) -> [f64; 4] {
    let z = (x - loc) / sc;
    let w = 1.0 + xi * z;
    let l = z * log1p_ratio(xi * z);
    let dl = [
        1.0 / (w * sc),
        -1.0 / (w * sc),
        -z / (w * sc),
        dl_dxi(z, xi),
    ];
    let t = libm::exp(-l);
    let mut out = [0.0; 4];
    match (kind, is_gpd) {
        (Kind::Cdf | Kind::Sf, false) => {
            let f = libm::exp(-t);
            for (out, dl) in out.iter_mut().zip(dl) {
                *out = f * t * dl;
            }
        }
        (Kind::Cdf | Kind::Sf, true) => {
            for (out, dl) in out.iter_mut().zip(dl) {
                *out = t * dl;
            }
        }
        _ => {
            let c = if is_gpd { -(1.0 + xi) } else { t - (1.0 + xi) };
            for (out, dl) in out.iter_mut().zip(dl) {
                *out = c * dl;
            }
            out[2] -= 1.0 / sc;
            out[3] -= l;
            if kind == Kind::Pdf {
                let lnf = if is_gpd {
                    -libm::log(sc) - (1.0 + xi) * l
                } else {
                    -libm::log(sc) - (1.0 + xi) * l - t
                };
                let f = libm::exp(lnf);
                for o in &mut out {
                    *o *= f;
                }
            }
        }
    }
    if kind == Kind::Sf {
        for o in &mut out {
            *o = -*o;
        }
    }
    out
}

/// Whether the slope of the inside branch at the upper edge `1 + xi z = 0` is 0.
fn edge_slope_zero(kind: Kind, xi: f64) -> bool {
    match kind {
        Kind::Pdf => xi > -0.5,
        Kind::LnPdf => false,
        Kind::Cdf | Kind::Sf => xi > -1.0,
    }
}

/// The step of the output across the upper edge (inside limit minus the outside value).
fn edge_step(kind: Kind, xi: f64, sc: f64) -> f64 {
    match kind {
        Kind::Pdf if xi > -1.0 => 0.0,
        Kind::Pdf if xi >= -1.0 => 1.0 / sc,
        Kind::Cdf | Kind::Sf => 0.0,
        _ => f64::INFINITY,
    }
}

fn edge_reason(kind: Kind) -> &'static str {
    match kind {
        Kind::Pdf => "the density jumps or has an infinite slope at the end of the support",
        Kind::LnPdf => "the log density is not bounded at the end of the support",
        Kind::Cdf | Kind::Sf => "the slope is not 0 at the end of the support",
    }
}

fn dist_eval(kind: Kind, is_gpd: bool, v: [f64; 4]) -> Eval<4> {
    let [x, loc, sc, xi] = v;
    let z = (x - loc) / sc;
    let w = 1.0 + xi * z;
    let zero = [0.0; 4];
    let wgrad = [xi / sc, -xi / sc, -xi * z / sc, z];
    let is_in = w > 0.0 && (!is_gpd || z >= 0.0);
    let g_in = if is_in {
        inside(kind, is_gpd, x, loc, sc, xi)
    } else {
        zero
    };
    let mut seams: [Option<Seam<4>>; 2] = [None, None];
    // The upper edge (GEV: both ends are this seam; GPD: only for z >= 0).
    if !is_gpd || z >= 0.0 {
        let step = edge_step(kind, xi, sc);
        let (ga, gb) = if is_in {
            (g_in, Some(zero))
        } else {
            (
                zero,
                if edge_slope_zero(kind, xi) {
                    Some(zero)
                } else {
                    None
                },
            )
        };
        seams[0] = Some(Seam {
            input: "x",
            w,
            wgrad,
            ga,
            gb,
            step,
            reason: edge_reason(kind),
        });
    }
    if is_gpd {
        // The lower end z = 0.
        let step = match kind {
            Kind::Pdf => 1.0 / sc,
            Kind::LnPdf => f64::INFINITY,
            Kind::Cdf | Kind::Sf => 0.0,
        };
        let (ga, gb) = if z >= 0.0 {
            (g_in, Some(zero))
        } else {
            (zero, Some(inside(kind, true, loc, loc, sc, xi)))
        };
        seams[1] = Some(Seam {
            input: "x",
            w: z,
            wgrad: [1.0 / sc, -1.0 / sc, -z / sc, 0.0],
            ga,
            gb,
            step,
            reason: "the function jumps or is not bounded at the lower end of the support",
        });
    }
    Eval {
        g: g_in,
        lim: [NO_LIM, NO_LIM, POS_LIM, NO_LIM],
        seams,
    }
}

/// The slope in p at an end of the support (p = 1 for xi < 0, or p = 0 for the GEV, xi > 0).
fn end_slope_p(xi: f64, sc: f64, at_zero: bool) -> f64 {
    if at_zero || xi > -1.0 {
        f64::INFINITY
    } else if xi >= -1.0 {
        sc
    } else {
        0.0
    }
}

fn quantile_eval(is_gpd: bool, v: [f64; 4]) -> Eval<4> {
    let [p, loc, sc, xi] = v;
    let _ = loc;
    let lim = [(0.0, 1.0), NO_LIM, POS_LIM, NO_LIM];
    // The plain function has already checked that `p` is in 0 to 1.
    let at_end = if is_gpd {
        p >= 1.0
    } else {
        p <= 0.0 || p >= 1.0
    };
    let g = if at_end {
        [
            end_slope_p(xi, sc, !is_gpd && p == 0.0),
            1.0,
            -1.0 / xi,
            sc / (xi * xi),
        ]
    } else if is_gpd {
        let y = -libm::log1p(-p);
        let vv = xi * y;
        [
            sc * libm::exp(vv) / (1.0 - p),
            1.0,
            y * exprel(vv),
            sc * y * y * exprel_prime(vv),
        ]
    } else {
        let lp = libm::log(p);
        let big_l = libm::log(-lp);
        let vv = -xi * big_l;
        [
            -sc * libm::exp(vv) / (p * lp),
            1.0,
            -big_l * exprel(vv),
            sc * big_l * big_l * exprel_prime(vv),
        ]
    };
    Eval {
        g,
        lim,
        seams: [None, None],
    }
}

// ---------------------------------------------------------------- moments

/// `Gamma(1 - xi)` pieces: `(g, g')` of `g(xi) = (Gamma(1 - xi) - 1) / xi`.
fn gev_mean_term(xi: f64) -> (f64, f64) {
    let lprime = -psi_1p(-xi);
    if xi.abs() <= SERIES {
        let r = -ln_gamma_1p_ratio(-xi);
        let rp = ln_gamma_ratio_prime(-xi);
        let l = xi * r;
        (r * exprel(l), rp * exprel(l) + r * exprel_prime(l) * lprime)
    } else {
        let l = ln_gamma_1p(-xi);
        (
            libm::expm1(l) / xi,
            (libm::exp(l) * lprime * xi - libm::expm1(l)) / (xi * xi),
        )
    }
}

fn gev_mean_eval(v: [f64; 3]) -> Eval<3> {
    let [_, sc, xi] = v;
    let (g, gp) = gev_mean_term(xi);
    Eval {
        g: [1.0, g, sc * gp],
        lim: [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 1.0)],
        seams: [None, None],
    }
}

fn gev_variance_eval(v: [f64; 3]) -> Eval<3> {
    let [_, sc, xi] = v;
    let l = ln_gamma_1p(-xi);
    let lprime = -psi_1p(-xi);
    let qprime = -2.0 * psi_1p(-2.0 * xi) + 2.0 * psi_1p(-xi);
    let (rho, rho_p) = if xi.abs() <= SERIES {
        let d = gamma_variance_ratio(xi);
        let q = d * xi * xi;
        (
            d * exprel(q),
            gamma_variance_ratio_prime(xi) * exprel(q) + d * exprel_prime(q) * qprime,
        )
    } else {
        let q = ln_gamma_1p(-2.0 * xi) - 2.0 * l;
        (
            libm::expm1(q) / (xi * xi),
            libm::exp(q) * qprime / (xi * xi) - 2.0 * libm::expm1(q) / (xi * xi * xi),
        )
    };
    let c = sc * sc * libm::exp(2.0 * l);
    Eval {
        g: [0.0, 2.0 * c * rho / sc, c * (2.0 * lprime * rho + rho_p)],
        lim: [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 0.5)],
        seams: [None, None],
    }
}

fn gpd_mean_eval(v: [f64; 3]) -> Eval<3> {
    let [_, sc, xi] = v;
    let d = 1.0 - xi;
    Eval {
        g: [1.0, 1.0 / d, sc / (d * d)],
        lim: [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 1.0)],
        seams: [None, None],
    }
}

// ---------------------------------------------------------------- the public functions

const N4: [&str; 4] = ["x", "loc", "scale", "shape"];
const NQ: [&str; 4] = ["p", "loc", "scale", "shape"];
const N3: [&str; 3] = ["loc", "scale", "shape"];

macro_rules! four {
    ($u:ident, $prop:ident, $plain:path, $names:expr, $first:literal, $eval:expr, $what:literal) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: ", $what, ".")]
        ///
        /// One [`Measured`] for each input, in the order of the plain function. The value has the
        /// bits of the plain result. Near an input limit or a seam the result has the `near_limit`
        /// warning; at a jump or where the slope is infinite it is an error (one output).
        ///
        /// Range: as the plain function; `std_dev` finite and not negative. Unit: as the plain
        /// function; `std_dev` has the unit of its input. Errors: [`UncertainError::Plain`] for an
        /// error of the plain call, `BadStdDev`, `Unavailable`.
        /// Provenance: first-order propagation; exact derivatives of the formulas of `spec/`.
        ///
        /// # Errors
        /// See above.
        ///
        /// # Examples
        /// ```
        /// use ricemath_extreme::uncertain::Measured;
        #[doc = concat!("use ricemath_extreme::", stringify!($u), ";")]
        /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
        #[doc = concat!("let r = ", stringify!($u), "(m(", $first, "), m(0.0), m(1.0), m(0.1)).unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        pub fn $u<T: Float>(
            a: Measured<T>,
            loc: Measured<T>,
            scale: Measured<T>,
            shape: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let values = [a.value(), loc.value(), scale.value(), shape.value()];
            let sds = [a.std_dev(), loc.std_dev(), scale.std_dev(), shape.std_dev()];
            run(&$names, values, sds, None, false, |v| $plain(v[0], v[1], v[2], v[3]), $eval)
                .map(|p| p.output)
        }

        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: arrays of values and standard deviations, an optional correlation matrix (symmetric, unit diagonal, positive semidefinite), and the full gradient (also of an exact input).")]
        ///
        /// Range, Unit: as the `_u` form. Provenance: as the `_u` form.
        ///
        /// # Errors
        /// `BadStdDev`, `BadCorrelation`, `Unavailable` (also when an exact input has an
        /// infinite slope), `Plain`.
        ///
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_extreme::", stringify!($prop), ";")]
        #[doc = concat!("let r = ", stringify!($prop), "([", $first, ", 0.0, 1.0, 0.1], [0.01; 4], None).unwrap();")]
        /// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
        /// ```
        pub fn $prop<T: Float>(
            values: [T; 4],
            std_devs: [T; 4],
            corr: Option<&[[f64; 4]; 4]>,
        ) -> Result<Propagated<T, 4>, UncertainError> {
            run(&$names, values, std_devs, corr, true, |v| $plain(v[0], v[1], v[2], v[3]), $eval)
        }
    };
}

four!(
    gev_pdf_u,
    gev_pdf_propagate,
    gev::gev_pdf,
    N4,
    "1.0",
    |v| dist_eval(Kind::Pdf, false, v),
    "the density"
);
four!(
    gev_ln_pdf_u,
    gev_ln_pdf_propagate,
    gev::gev_ln_pdf,
    N4,
    "1.0",
    |v| dist_eval(Kind::LnPdf, false, v),
    "the log density"
);
four!(
    gev_cdf_u,
    gev_cdf_propagate,
    gev::gev_cdf,
    N4,
    "1.0",
    |v| dist_eval(Kind::Cdf, false, v),
    "the distribution function"
);
four!(
    gev_sf_u,
    gev_sf_propagate,
    gev::gev_sf,
    N4,
    "1.0",
    |v| dist_eval(Kind::Sf, false, v),
    "the survival function"
);
four!(
    gev_quantile_u,
    gev_quantile_propagate,
    gev::gev_quantile,
    NQ,
    "0.9",
    |v| quantile_eval(false, v),
    "the quantile"
);
four!(
    gpd_pdf_u,
    gpd_pdf_propagate,
    gpd::gpd_pdf,
    N4,
    "1.0",
    |v| dist_eval(Kind::Pdf, true, v),
    "the density"
);
four!(
    gpd_ln_pdf_u,
    gpd_ln_pdf_propagate,
    gpd::gpd_ln_pdf,
    N4,
    "1.0",
    |v| dist_eval(Kind::LnPdf, true, v),
    "the log density"
);
four!(
    gpd_cdf_u,
    gpd_cdf_propagate,
    gpd::gpd_cdf,
    N4,
    "1.0",
    |v| dist_eval(Kind::Cdf, true, v),
    "the distribution function"
);
four!(
    gpd_sf_u,
    gpd_sf_propagate,
    gpd::gpd_sf,
    N4,
    "1.0",
    |v| dist_eval(Kind::Sf, true, v),
    "the survival function"
);
four!(
    gpd_quantile_u,
    gpd_quantile_propagate,
    gpd::gpd_quantile,
    NQ,
    "0.9",
    |v| quantile_eval(true, v),
    "the quantile"
);

macro_rules! three {
    ($u:ident, $prop:ident, $plain:path, $eval:expr, $what:literal) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: ", $what, ".")]
        ///
        /// One [`Measured`] for each input, in the order of the plain function. The value has the
        /// bits of the plain result. Within 2 standard deviations of a limit of an input the
        /// result has the `near_limit` warning.
        ///
        /// Range: as the plain function. Unit: as the plain function. Errors: `Plain`,
        /// `BadStdDev`, `Unavailable`. Provenance: exact derivatives of the formulas of `spec/`.
        ///
        /// # Errors
        /// See above.
        ///
        /// # Examples
        /// ```
        /// use ricemath_extreme::uncertain::Measured;
        #[doc = concat!("use ricemath_extreme::", stringify!($u), ";")]
        /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
        #[doc = concat!("let r = ", stringify!($u), "(m(0.0), m(1.0), m(0.1)).unwrap();")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        pub fn $u<T: Float>(
            loc: Measured<T>,
            scale: Measured<T>,
            shape: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let values = [loc.value(), scale.value(), shape.value()];
            let sds = [loc.std_dev(), scale.std_dev(), shape.std_dev()];
            run(&N3, values, sds, None, false, |v| $plain(v[0], v[1], v[2]), $eval)
                .map(|p| p.output)
        }

        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient.")]
        ///
        /// Range, Unit, Provenance: as the `_u` form.
        ///
        /// # Errors
        /// `BadStdDev`, `BadCorrelation`, `Unavailable`, `Plain`.
        ///
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_extreme::", stringify!($prop), ";")]
        #[doc = concat!("let r = ", stringify!($prop), "([0.0, 1.0, 0.1], [0.01; 3], None).unwrap();")]
        /// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
        /// ```
        pub fn $prop<T: Float>(
            values: [T; 3],
            std_devs: [T; 3],
            corr: Option<&[[f64; 3]; 3]>,
        ) -> Result<Propagated<T, 3>, UncertainError> {
            run(&N3, values, std_devs, corr, true, |v| $plain(v[0], v[1], v[2]), $eval)
        }
    };
}

three!(
    gev_mean_u,
    gev_mean_propagate,
    moments::gev_mean,
    gev_mean_eval,
    "the mean"
);
three!(
    gev_variance_u,
    gev_variance_propagate,
    moments::gev_variance,
    gev_variance_eval,
    "the variance"
);
three!(
    gpd_mean_u,
    gpd_mean_propagate,
    moments::gpd_mean,
    gpd_mean_eval,
    "the mean"
);

// ---------------------------------------------------------------- part 2: kernels

fn gpd_variance_eval(v: [f64; 3]) -> Eval<3> {
    let [_, sc, xi] = v;
    let d = 1.0 - xi;
    let e = 1.0 - 2.0 * xi;
    let var = sc * sc / (d * d * e);
    Eval {
        g: [0.0, 2.0 * var / sc, var * (2.0 / d + 2.0 / e)],
        lim: [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 0.5)],
        seams: [None, None],
    }
}

/// `a_n(xi) = (n^xi - 1) / xi` and its derivative in `xi`.
fn a_term_d(xi: f64, n: f64) -> (f64, f64) {
    let ln = libm::log(n);
    let t = xi * ln;
    (ln * exprel(t), ln * ln * exprel_prime(t))
}

/// `Gamma(1 - xi)` and its derivative in `xi`.
fn gamma_1m(xi: f64) -> (f64, f64) {
    let g = libm::exp(ln_gamma_1p(-xi));
    (g, g * -psi_1p(-xi))
}

fn gev_l1_eval(v: [f64; 3]) -> Eval<3> {
    let mut e = gev_mean_eval(v);
    e.lim = [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 1.0)];
    e
}

fn gev_l2_eval(v: [f64; 3]) -> Eval<3> {
    let [_, sc, xi] = v;
    let (g, gp) = gamma_1m(xi);
    let (a2, a2p) = a_term_d(xi, 2.0);
    Eval {
        g: [0.0, g * a2, sc * (gp * a2 + g * a2p)],
        lim: [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 1.0)],
        seams: [None, None],
    }
}

fn gev_t3_eval(v: [f64; 3]) -> Eval<3> {
    let xi = v[2];
    let (a2, a2p) = a_term_d(xi, 2.0);
    let (a3, a3p) = a_term_d(xi, 3.0);
    Eval {
        g: [0.0, 0.0, 2.0 * (a3p * a2 - a3 * a2p) / (a2 * a2)],
        lim: [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 1.0)],
        seams: [None, None],
    }
}

fn gev_l_kurtosis_eval(v: [f64; 1]) -> Eval<1> {
    let xi = v[0];
    let (a2, a2p) = a_term_d(xi, 2.0);
    let (a3, a3p) = a_term_d(xi, 3.0);
    let (a4, a4p) = a_term_d(xi, 4.0);
    let num = 5.0 * a4 - 10.0 * a3 + 6.0 * a2;
    let nump = 5.0 * a4p - 10.0 * a3p + 6.0 * a2p;
    Eval {
        g: [(nump * a2 - num * a2p) / (a2 * a2)],
        lim: [(f64::NEG_INFINITY, 1.0)],
        seams: [None, None],
    }
}

fn gpd_l1_eval(v: [f64; 3]) -> Eval<3> {
    let mut e = gpd_mean_eval(v);
    e.lim = [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 1.0)];
    e
}

fn gpd_l2_eval(v: [f64; 3]) -> Eval<3> {
    let [_, sc, xi] = v;
    let d = 1.0 - xi;
    let e = 2.0 - xi;
    Eval {
        g: [
            0.0,
            1.0 / (d * e),
            sc * (1.0 / (d * d * e) + 1.0 / (d * e * e)),
        ],
        lim: [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 1.0)],
        seams: [None, None],
    }
}

fn gpd_t3_eval(v: [f64; 3]) -> Eval<3> {
    let d = 3.0 - v[2];
    Eval {
        g: [0.0, 0.0, 4.0 / (d * d)],
        lim: [NO_LIM, POS_LIM, (f64::NEG_INFINITY, 1.0)],
        seams: [None, None],
    }
}

fn gpd_l_kurtosis_eval(v: [f64; 1]) -> Eval<1> {
    let xi = v[0];
    let n = (1.0 + xi) * (2.0 + xi);
    let np = 3.0 + 2.0 * xi;
    let d = (3.0 - xi) * (4.0 - xi);
    let dp = -(7.0 - 2.0 * xi);
    Eval {
        g: [(np * d - n * dp) / (d * d)],
        lim: [(f64::NEG_INFINITY, 1.0)],
        seams: [None, None],
    }
}

fn gev_return_level_eval(v: [f64; 4]) -> Eval<4> {
    let [p, _, sc, xi] = v;
    let y = -libm::log1p(-1.0 / p);
    let ly = libm::log(y);
    let t = -xi * ly;
    let dy_dp = -1.0 / (p * (p - 1.0));
    let d_ly = sc * (-exprel(t) - t * exprel_prime(t));
    Eval {
        g: [
            d_ly * dy_dp / y,
            1.0,
            -ly * exprel(t),
            sc * ly * ly * exprel_prime(t),
        ],
        lim: [(1.0, f64::INFINITY), NO_LIM, POS_LIM, NO_LIM],
        seams: [None, None],
    }
}

fn gpd_return_level_eval(v: [f64; 5]) -> Eval<5> {
    let [p, r, _, sc, xi] = v;
    let lm = libm::log(p * r);
    let t = xi * lm;
    let dl = sc * (exprel(t) + t * exprel_prime(t));
    Eval {
        g: [
            dl / p,
            dl / r,
            1.0,
            lm * exprel(t),
            sc * lm * lm * exprel_prime(t),
        ],
        lim: [
            (1.0 / r, f64::INFINITY),
            (1.0 / p, 1.0),
            NO_LIM,
            POS_LIM,
            NO_LIM,
        ],
        seams: [None, None],
    }
}

fn gev_return_period_eval(v: [f64; 4]) -> Eval<4> {
    let [x, loc, sc, xi] = v;
    let mut e = dist_eval(Kind::Sf, false, v);
    let s = gev::gev_sf::<f64>(x, loc, sc, xi).unwrap_or(1.0);
    let k = -1.0 / (s * s);
    for gi in &mut e.g {
        *gi *= k;
    }
    if xi < 0.0 {
        // S goes to 0 at the upper end: the slope of 1/S is infinite only at the edge.
        e.seams = [None, None];
        e.lim[0] = (f64::NEG_INFINITY, loc - sc / xi);
    } else {
        for seam in e.seams.iter_mut().flatten() {
            // S = 1 at the lower end: 1/S has the slope of S times -1.
            for gi in &mut seam.ga {
                *gi = -*gi;
            }
            if let Some(gb) = seam.gb.as_mut() {
                for gi in gb {
                    *gi = -*gi;
                }
            }
        }
    }
    e
}

fn gpd_return_period_eval(v: [f64; 5]) -> Eval<5> {
    let [x, r, thr, sc, xi] = v;
    let z = (x - thr) / sc;
    let w = 1.0 + xi * z;
    let l = z * log1p_ratio(xi * z);
    let t = libm::exp(l) / r;
    let dl = [
        1.0 / (w * sc),
        -1.0 / (w * sc),
        -z / (w * sc),
        dl_dxi(z, xi),
    ];
    let upper = if xi < 0.0 {
        thr - sc / xi
    } else {
        f64::INFINITY
    };
    Eval {
        g: [t * dl[0], -t / r, t * dl[1], t * dl[2], t * dl[3]],
        lim: [
            (thr, upper),
            (0.0, 1.0),
            (f64::NEG_INFINITY, x),
            POS_LIM,
            NO_LIM,
        ],
        seams: [None, None],
    }
}

fn gpd_mean_excess_eval(v: [f64; 4]) -> Eval<4> {
    let [x, thr, sc, xi] = v;
    let d = 1.0 - xi;
    let upper = if xi < 0.0 {
        thr - sc / xi
    } else {
        f64::INFINITY
    };
    Eval {
        g: [xi / d, -xi / d, 1.0 / d, (sc + x - thr) / (d * d)],
        lim: [
            (thr, upper),
            (f64::NEG_INFINITY, x),
            POS_LIM,
            (f64::NEG_INFINITY, 1.0),
        ],
        seams: [None, None],
    }
}

// ---------------------------------------------------------------- part 2: public functions

macro_rules! generic {
    ($n:literal, $names:expr, $u:ident, $prop:ident, $plain:path, [$($a:ident),+], $eval:expr, $what:literal, $ex:literal, $ep:literal) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: ", $what, ".")]
        ///
        /// One [`Measured`] for each real input, in the order of the plain function. The value has
        /// the bits of the plain result. Within 2 standard deviations of a limit of an input the
        /// result has the `near_limit` warning.
        ///
        /// Range: as the plain function. Unit: as the plain function; `std_dev` has the unit of
        /// its input. Errors: `Plain`, `BadStdDev`, `Unavailable`.
        /// Provenance: exact derivatives of the formulas of `spec/`.
        ///
        /// # Errors
        /// See above.
        ///
        /// # Examples
        /// ```
        /// use ricemath_extreme::uncertain::Measured;
        #[doc = concat!("use ricemath_extreme::", stringify!($u), ";")]
        /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
        #[doc = concat!("let r = ", stringify!($u), "(", $ex, ").unwrap();")]
        /// assert!(r.std_dev >= 0.0);
        /// ```
        pub fn $u<T: Float>($($a: Measured<T>),+) -> Result<Uncertain<T>, UncertainError> {
            let values = [$($a.value()),+];
            let sds = [$($a.std_dev()),+];
            let plain = |v: [T; $n]| {
                let [$($a),+] = v;
                $plain($($a),+)
            };
            run(&$names, values, sds, None, false, plain, $eval).map(|p| p.output)
        }

        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: arrays of values and standard deviations, an optional correlation matrix (symmetric, unit diagonal, positive semidefinite), and the full gradient (also of an exact input).")]
        ///
        /// Range, Unit, Provenance: as the `_u` form.
        ///
        /// # Errors
        /// `BadStdDev`, `BadCorrelation`, `Unavailable` (also for an exact input), `Plain`.
        ///
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_extreme::", stringify!($prop), ";")]
        #[doc = concat!("let r = ", stringify!($prop), "(", $ep, ").unwrap();")]
        /// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
        /// ```
        pub fn $prop<T: Float>(
            values: [T; $n],
            std_devs: [T; $n],
            corr: Option<&[[f64; $n]; $n]>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            let plain = |v: [T; $n]| {
                let [$($a),+] = v;
                $plain($($a),+)
            };
            run(&$names, values, std_devs, corr, true, plain, $eval)
        }
    };
}
generic!(
    3,
    N3,
    gpd_variance_u,
    gpd_variance_propagate,
    moments::gpd_variance,
    [loc, scale, shape],
    gpd_variance_eval,
    "the variance",
    "m(0.0), m(1.0), m(0.1)",
    "[0.0, 1.0, 0.1], [0.01; 3], None"
);
generic!(
    1,
    ["shape"],
    gev_l_kurtosis_u,
    gev_l_kurtosis_propagate,
    lmoments::gev_l_kurtosis,
    [shape],
    gev_l_kurtosis_eval,
    "the L-kurtosis",
    "m(0.1)",
    "[0.1], [0.01], None"
);
generic!(
    1,
    ["shape"],
    gpd_l_kurtosis_u,
    gpd_l_kurtosis_propagate,
    lmoments::gpd_l_kurtosis,
    [shape],
    gpd_l_kurtosis_eval,
    "the L-kurtosis",
    "m(0.1)",
    "[0.1], [0.01], None"
);
generic!(
    4,
    ["period", "loc", "scale", "shape"],
    gev_return_level_u,
    gev_return_level_propagate,
    return_level::gev_return_level,
    [period, loc, scale, shape],
    gev_return_level_eval,
    "the return level",
    "m(100.0), m(0.0), m(1.0), m(0.1)",
    "[100.0, 0.0, 1.0, 0.1], [0.01; 4], None"
);
generic!(
    5,
    ["period", "rate", "threshold", "scale", "shape"],
    gpd_return_level_u,
    gpd_return_level_propagate,
    return_level::gpd_return_level,
    [period, rate, threshold, scale, shape],
    gpd_return_level_eval,
    "the return level",
    "m(100.0), m(0.5), m(0.0), m(1.0), m(0.1)",
    "[100.0, 0.5, 0.0, 1.0, 0.1], [0.01; 5], None"
);
generic!(
    4,
    ["level", "loc", "scale", "shape"],
    gev_return_period_u,
    gev_return_period_propagate,
    return_level::gev_return_period,
    [level, loc, scale, shape],
    gev_return_period_eval,
    "the return period",
    "m(3.0), m(0.0), m(1.0), m(0.1)",
    "[3.0, 0.0, 1.0, 0.1], [0.01; 4], None"
);
generic!(
    5,
    ["level", "rate", "threshold", "scale", "shape"],
    gpd_return_period_u,
    gpd_return_period_propagate,
    return_level::gpd_return_period,
    [level, rate, threshold, scale, shape],
    gpd_return_period_eval,
    "the return period",
    "m(3.0), m(0.5), m(0.0), m(1.0), m(0.1)",
    "[3.0, 0.5, 0.0, 1.0, 0.1], [0.01; 5], None"
);
generic!(
    4,
    ["level", "threshold", "scale", "shape"],
    gpd_mean_excess_u,
    gpd_mean_excess_propagate,
    threshold::gpd_mean_excess,
    [level, threshold, scale, shape],
    gpd_mean_excess_eval,
    "the mean excess",
    "m(3.0), m(0.0), m(1.0), m(0.1)",
    "[3.0, 0.0, 1.0, 0.1], [0.01; 4], None"
);

/// The L-moments with an uncertainty: each field is a result or the reason it is unavailable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LMomentsU<T> {
    /// The first L-moment.
    pub l1: Field<T>,
    /// The second L-moment.
    pub l2: Field<T>,
    /// The L-skewness (the third field of [`LMoments`]).
    pub l3: Field<T>,
}

/// The `_propagate` result of the L-moments: the gradient of each field with respect to
/// (loc, scale, shape), or the reason it is unavailable.
pub type LMomentsPropagated<T> = [Result<Propagated<T, 3>, Unavailable>; 3];

fn lmoments_prop<T: Float>(
    values: [T; 3],
    sds: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
    plain: impl Fn([T; 3]) -> Result<LMoments<T>, Error>,
    evals: [fn([f64; 3]) -> Eval<3>; 3],
    propagate: bool,
) -> Result<LMomentsPropagated<T>, UncertainError> {
    let [first, second, third] = evals;
    let one = |k: usize, eval| {
        let pick = |v: [T; 3]| {
            plain(v).map(|m| match k {
                0 => m.l1,
                1 => m.l2,
                _ => m.l3,
            })
        };
        match run(&N3, values, sds, corr, propagate, pick, eval) {
            Ok(p) => Ok(Ok(p)),
            Err(UncertainError::Unavailable(u)) => Ok(Err(u)),
            Err(e) => Err(e),
        }
    };
    Ok([one(0, first)?, one(1, second)?, one(2, third)?])
}

macro_rules! lmom {
    ($u:ident, $prop:ident, $plain:path, $e1:ident, $e2:ident, $e3:ident, $what:literal) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: ", $what, ".")]
        ///
        /// One [`Measured`] for each input (loc, scale, shape). The values have the bits of the
        /// plain result. A field that is unavailable at a point carries its reason; the others are
        /// normal. Within 2 standard deviations of a limit the field has the `near_limit` warning.
        ///
        /// Range, Unit: as the plain function. Provenance: exact derivatives of `spec/`.
        ///
        /// # Errors
        /// `Plain`, `BadStdDev`.
        ///
        /// # Examples
        /// ```
        /// use ricemath_extreme::uncertain::Measured;
        #[doc = concat!("use ricemath_extreme::", stringify!($u), ";")]
        /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
        #[doc = concat!("let r = ", stringify!($u), "(m(0.0), m(1.0), m(0.1)).unwrap();")]
        /// assert!(r.l1.is_ok());
        /// ```
        pub fn $u<T: Float>(
            loc: Measured<T>,
            scale: Measured<T>,
            shape: Measured<T>,
        ) -> Result<LMomentsU<T>, UncertainError> {
            let values = [loc.value(), scale.value(), shape.value()];
            let sds = [loc.std_dev(), scale.std_dev(), shape.std_dev()];
            let r = lmoments_prop(
                values,
                sds,
                None,
                |v| $plain(v[0], v[1], v[2]),
                [$e1, $e2, $e3],
                false,
            )?;
            Ok(LMomentsU {
                l1: r[0].map(|p| p.output),
                l2: r[1].map(|p| p.output),
                l3: r[2].map(|p| p.output),
            })
        }

        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient of each field.")]
        ///
        /// Range, Unit, Provenance: as the `_u` form.
        ///
        /// # Errors
        /// `BadStdDev`, `BadCorrelation`, `Plain`.
        ///
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_extreme::", stringify!($prop), ";")]
        #[doc = concat!("let r = ", stringify!($prop), "([0.0, 1.0, 0.1], [0.01; 3], None).unwrap();")]
        /// assert!(r[0].is_ok());
        /// ```
        pub fn $prop<T: Float>(
            values: [T; 3],
            std_devs: [T; 3],
            corr: Option<&[[f64; 3]; 3]>,
        ) -> Result<LMomentsPropagated<T>, UncertainError> {
            lmoments_prop(
                values,
                std_devs,
                corr,
                |v| $plain(v[0], v[1], v[2]),
                [$e1, $e2, $e3],
                true,
            )
        }
    };
}

lmom!(
    gev_l_moments_u,
    gev_l_moments_propagate,
    lmoments::gev_l_moments,
    gev_l1_eval,
    gev_l2_eval,
    gev_t3_eval,
    "the L-moments"
);
lmom!(
    gpd_l_moments_u,
    gpd_l_moments_propagate,
    lmoments::gpd_l_moments,
    gpd_l1_eval,
    gpd_l2_eval,
    gpd_t3_eval,
    "the L-moments"
);

// ---------------------------------------------------------------- return level gradients

fn gev_gradient_eval<const K: usize>(v: [f64; 4]) -> Eval<4> {
    let [p, _, sc, xi] = v;
    let y = -libm::log1p(-1.0 / p);
    let ly = libm::log(y);
    let t = -xi * ly;
    let dly = -1.0 / (p * (p - 1.0)) / y;
    let g = match K {
        0 => [0.0; 4],
        1 => [
            -dly * (exprel(t) + t * exprel_prime(t)),
            0.0,
            0.0,
            ly * ly * exprel_prime(t),
        ],
        _ => [
            sc * dly * ly * (2.0 * exprel_prime(t) + t * exprel_second(t)),
            0.0,
            ly * ly * exprel_prime(t),
            -sc * ly * ly * ly * exprel_second(t),
        ],
    };
    Eval {
        g,
        lim: [(1.0, f64::INFINITY), NO_LIM, POS_LIM, NO_LIM],
        seams: [None, None],
    }
}

fn gpd_gradient_eval<const K: usize>(v: [f64; 5]) -> Eval<5> {
    let [p, r, _, sc, xi] = v;
    let lm = libm::log(p * r);
    let t = xi * lm;
    let et = libm::exp(t);
    let (e1, e2) = (exprel_prime(t), exprel_second(t));
    let g = match K {
        0 => [
            sc * et * xi / (p * r),
            sc * et * (xi - 1.0) / (r * r),
            0.0,
            et / r,
            sc * et * lm / r,
        ],
        1 => {
            let d = exprel(t) + t * e1;
            [d / p, d / r, 0.0, 0.0, lm * lm * e1]
        }
        _ => {
            let d = sc * lm * (2.0 * e1 + t * e2);
            [d / p, d / r, 0.0, lm * lm * e1, sc * lm * lm * lm * e2]
        }
    };
    Eval {
        g,
        lim: [
            (1.0 / r, f64::INFINITY),
            (1.0 / p, 1.0),
            NO_LIM,
            POS_LIM,
            NO_LIM,
        ],
        seams: [None, None],
    }
}

/// The gradient of the return level with an uncertainty: each component is a result or the
/// reason it is unavailable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientU<T> {
    /// The first component (`loc` for the GEV, `rate` for the GPD).
    pub first: Field<T>,
    /// The `scale` component.
    pub scale: Field<T>,
    /// The `shape` component.
    pub shape: Field<T>,
}

/// The `_propagate` result of a return-level gradient: for each component the gradient with
/// respect to all inputs, or the reason it is unavailable.
pub type GradientPropagated<T, const N: usize> = [Result<Propagated<T, N>, Unavailable>; 3];

fn gradient_prop<T: Float, const N: usize>(
    names: &[&'static str; N],
    values: [T; N],
    sds: [T; N],
    corr: Option<&[[f64; N]; N]>,
    plain: impl Fn([T; N]) -> Result<[T; 3], Error>,
    evals: [fn([f64; N]) -> Eval<N>; 3],
    propagate: bool,
) -> Result<GradientPropagated<T, N>, UncertainError> {
    let [first, second, third] = evals;
    let one = |k: usize, eval| {
        let pick = |v: [T; N]| {
            plain(v).map(|[first, scale, shape]| match k {
                0 => first,
                1 => scale,
                _ => shape,
            })
        };
        match run(names, values, sds, corr, propagate, pick, eval) {
            Ok(p) => Ok(Ok(p)),
            Err(UncertainError::Unavailable(u)) => Ok(Err(u)),
            Err(e) => Err(e),
        }
    };
    Ok([one(0, first)?, one(1, second)?, one(2, third)?])
}

macro_rules! gradient {
    ($n:literal, $names:expr, $u:ident, $prop:ident, $plain:path, [$($a:ident),+], $evals:expr, $ex:literal, $ep:literal) => {
        #[doc = concat!("The uncertain form of [`", stringify!($plain), "`]: each component of the gradient is one output.")]
        ///
        /// One [`Measured`] for each input, in the order of the plain function. The values have
        /// the bits of the plain result. A component that is unavailable at a point carries its
        /// reason; the others are normal. Within 2 standard deviations of a limit of an input the
        /// component has the `near_limit` warning.
        ///
        /// Range, Unit: as the plain function. Provenance: exact second derivatives of `spec/`
        /// (series near shape 0).
        ///
        /// # Errors
        /// `Plain`, `BadStdDev`.
        ///
        /// # Examples
        /// ```
        /// use ricemath_extreme::uncertain::Measured;
        #[doc = concat!("use ricemath_extreme::", stringify!($u), ";")]
        /// let m = |v: f64| Measured::new(v, 0.01).unwrap();
        #[doc = concat!("let r = ", stringify!($u), "(", $ex, ").unwrap();")]
        /// assert!(r.scale.is_ok());
        /// ```
        pub fn $u<T: Float>($($a: Measured<T>),+) -> Result<GradientU<T>, UncertainError> {
            let values = [$($a.value()),+];
            let sds = [$($a.std_dev()),+];
            let r = gradient_prop(
                &$names,
                values,
                sds,
                None,
                |v: [T; $n]| {
                    let [$($a),+] = v;
                    $plain($($a),+)
                },
                $evals,
                false,
            )?;
            Ok(GradientU {
                first: r[0].map(|p| p.output),
                scale: r[1].map(|p| p.output),
                shape: r[2].map(|p| p.output),
            })
        }

        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: arrays of values and standard deviations, an optional correlation matrix (symmetric, unit diagonal, positive semidefinite), and the full gradient of each component.")]
        ///
        /// Range, Unit, Provenance: as the `_u` form.
        ///
        /// # Errors
        /// `BadStdDev`, `BadCorrelation`, `Plain`.
        ///
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_extreme::", stringify!($prop), ";")]
        #[doc = concat!("let r = ", stringify!($prop), "(", $ep, ").unwrap();")]
        /// assert!(r[1].is_ok());
        /// ```
        pub fn $prop<T: Float>(
            values: [T; $n],
            std_devs: [T; $n],
            corr: Option<&[[f64; $n]; $n]>,
        ) -> Result<GradientPropagated<T, $n>, UncertainError> {
            gradient_prop(
                &$names,
                values,
                std_devs,
                corr,
                |v: [T; $n]| {
                    let [$($a),+] = v;
                    $plain($($a),+)
                },
                $evals,
                true,
            )
        }
    };
}

gradient!(
    4,
    ["period", "loc", "scale", "shape"],
    gev_return_level_gradient_u,
    gev_return_level_gradient_propagate,
    return_level::gev_return_level_gradient,
    [period, loc, scale, shape],
    [
        gev_gradient_eval::<0>,
        gev_gradient_eval::<1>,
        gev_gradient_eval::<2>
    ],
    "m(100.0), m(0.0), m(1.0), m(0.1)",
    "[100.0, 0.0, 1.0, 0.1], [0.01; 4], None"
);
gradient!(
    5,
    ["period", "rate", "threshold", "scale", "shape"],
    gpd_return_level_gradient_u,
    gpd_return_level_gradient_propagate,
    return_level::gpd_return_level_gradient,
    [period, rate, threshold, scale, shape],
    [
        gpd_gradient_eval::<0>,
        gpd_gradient_eval::<1>,
        gpd_gradient_eval::<2>
    ],
    "m(100.0), m(0.5), m(0.0), m(1.0), m(0.1)",
    "[100.0, 0.5, 0.0, 1.0, 0.1], [0.01; 5], None"
);
