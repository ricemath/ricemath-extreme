//! WebAssembly module with a plain C ABI for the extreme value functions.
//! The host writes an argument list, calls one numbered export and reads a result list or an
//! error record. The module has no import. See `docs/wasm.md` for the ABI.
#[rustfmt::skip]
mod abi {
use core::cell::RefCell;
use core::cmp::Ordering;
use core::ffi::CStr;
use ricemath_extreme::uncertain::{Propagated, Unavailable, UncertainError};
use ricemath_extreme::{Error, Float, LMoments, Params, gev, gev_mle, gpd, gpd_mle, likelihood, lmoments, moments,
    pwm_fit, return_level, sample, threshold};
use ricemath_extreme_capi::{Fault as CoreFault, RmExtremeErrorDetail, fault_of};
/// Status of a call that the module itself rejects.
pub const RM_EXTREME_WASM_BAD_CALL: i32 = 100;
/// The most values that an argument list may hold.
pub const MAX_VALUES: usize = 16_777_216;
const MAX_VALUES_U32: u32 = 16_777_216;
/// Names of the functions; the index is the function number (0 to 30: order of the C exports).
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 51] = [
    c"sample_l_moments", c"gev_fit_pwm", c"gpd_fit_pwm", c"gev_fit_mle", c"gpd_fit_mle",
    c"gev_log_likelihood", c"gpd_log_likelihood", c"mean_excess", c"gev_return_level",
    c"gpd_return_level", c"gpd_mean_excess", c"gev_return_level_gradient",
    c"gev_return_level_variance", c"gpd_return_level_gradient", c"gpd_return_level_variance",
    c"gev_pdf", c"gev_ln_pdf", c"gev_cdf", c"gev_sf", c"gev_quantile", c"gpd_pdf", c"gpd_ln_pdf",
    c"gpd_cdf", c"gpd_sf", c"gpd_quantile", c"gev_mean", c"gev_variance", c"gpd_mean",
    c"gpd_variance", c"gev_l_moments", c"gpd_l_moments", c"gpd_profile_log_likelihood",
    c"gpd_shape_profile_interval", c"gev_r_largest_log_likelihood",
    c"point_process_log_likelihood", c"gev_score", c"gev_observed_information", c"gpd_score",
    c"gpd_observed_information", c"gev_l_kurtosis", c"gpd_l_kurtosis", c"gev_return_period",
    c"gpd_return_period", c"gev_return_level_interval", c"gpd_return_level_interval",
    c"runs_cluster_count", c"runs_extremal_index", c"intervals_extremal_index", c"hill_estimator",
    c"moment_estimator", c"pickands_estimator",
];
/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The module rejected the call: wrong count, unknown number or too many values.
    BadCall(&'static str),
    /// The core function returned an error.
    Core(CoreFault),
    /// A measured-call failure: status code, field name and reason.
    Measured(i32, &'static str, &'static str),
}
const X4: [&str; 5] = ["x", "loc", "scale", "shape", "out"];
const P4: [&str; 5] = ["p", "loc", "scale", "shape", "out"];
const M3: [&str; 4] = ["loc", "scale", "shape", "out"];
const WRONG: Fault = Fault::BadCall("wrong argument count");
type Fn4<T> = fn(T, T, T, T) -> Result<T, Error>;
type Fn3<T> = fn(T, T, T) -> Result<T, Error>;
type Sample3<T> = fn(&[T], T, T, T) -> Result<T, Error>;
fn core<R>(result: Result<R, Error>, names: &[&str]) -> Result<R, Fault> {
    result.map_err(|e| Fault::Core(fault_of(&e, names)))
}
fn exact<T: Float, const N: usize>(args: &[f64]) -> Result<[T; N], Fault> {
    <[f64; N]>::try_from(args).map(|a| a.map(T::from_f64)).map_err(|_| WRONG)
}
/// Splits `N` leading scalars from the data that is the rest of the list.
fn lead<T: Float, const N: usize>(args: &[f64]) -> Result<([T; N], Vec<T>), Fault> {
    let (head, rest) = args.split_at_checked(N).ok_or(WRONG)?;
    Ok((exact::<T, N>(head)?, rest.iter().map(|v| T::from_f64(*v)).collect()))
}
fn push<T: Float>(out: &mut Vec<f64>, values: impl IntoIterator<Item = T>) {
    out.extend(values.into_iter().map(Float::to_f64));
}
/// The count `v` as an integer, or `None` when it is not a whole count in range.
fn count_of(v: f64) -> Option<usize> {
    let (mut low, mut high) = (0_u32, MAX_VALUES_U32);
    while low <= high {
        let mid = low + (high - low) / 2;
        match f64::from(mid).total_cmp(&v) {
            Ordering::Equal => return usize::try_from(mid).ok(),
            Ordering::Less => low = mid.checked_add(1)?,
            Ordering::Greater => high = mid.checked_sub(1)?,
        }
    }
    None
}
/// Names for `fault_of`: the data pair, then `tail`, then the output.
fn names(tail: &[&'static str]) -> Vec<&'static str> {
    ["data", "data_len"].iter().chain(tail).copied().chain(["out"]).collect()
}
/// The calls of the likelihood family whose list ends in a data slice.
fn call_data<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        31 | 32 => {
            let ([th, x], d) = lead::<T, 2>(args)?;
            let r = if function == 31 {
                (gpd_mle::gpd_profile_log_likelihood(&d, th, x), "shape")
            } else {
                (gpd_mle::gpd_shape_profile_interval(&d, th, x), "critical")
            };
            push(out, core(r.0, &names(&["threshold", r.1]))?);
        }
        33 => {
            let r = count_of(args.first().copied().unwrap_or(f64::NAN));
            let r = r.ok_or(Fault::BadCall("r is not a whole count"))?;
            let ([_, loc, scale, shape], d) = lead::<T, 4>(args)?;
            let v = likelihood::gev_r_largest_log_likelihood(&d, r, loc, scale, shape);
            push(out, [core(v, &names(&["r", "loc", "scale", "shape"]))?]);
        }
        34 => {
            let ([th, blocks, loc, scale, shape], d) = lead::<T, 5>(args)?;
            let v = likelihood::point_process_log_likelihood(&d, th, blocks, loc, scale, shape);
            push(out, [core(v, &names(&["threshold", "blocks", "loc", "scale", "shape"]))?]);
        }
        35..=38 => {
            let ([x, y, z], d) = lead::<T, 3>(args)?;
            let n = names(&[if function < 37 { "loc" } else { "threshold" }, "scale", "shape"]);
            match function {
                35 => push(out, core(likelihood::gev_score(&d, x, y, z), &n)?),
                36 => push(out, core(likelihood::gev_observed_information(&d, x, y, z), &n)?.into_iter().flatten()),
                37 => push(out, core(likelihood::gpd_score(&d, x, y, z), &n)?),
                _ => push(out, core(likelihood::gpd_observed_information(&d, x, y, z), &n)?.into_iter().flatten()),
            }
        }
        _ => return Err(Fault::BadCall("unknown function number")),
    }
    Ok(())
}
fn lm<T: Float>(l: LMoments<T>) -> [T; 4] { [l.l1, l.l2, l.l3, l.t3] }
fn pr<T: Float>(p: Params<T>) -> [T; 3] { [p.loc, p.scale, p.shape] }
/// The scalar calls of return levels, periods, L-moments and mean excess (numbers 8 to 14, 29, 30, 39 to 44).
fn call_scalar<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let five = matches!(function, 9 | 13 | 14 | 42 | 44);
    let k = match function { 39 | 40 => 1, 29 | 30 => 3, 8 | 10 | 11 | 12 | 41 | 43 => 4, _ => 5 };
    let cov = matches!(function, 12 | 14 | 43 | 44);
    let total = k + if cov { 9 } else { 0 } + usize::from(matches!(function, 43 | 44));
    if args.len() != total {
        return Err(WRONG);
    }
    let v: Vec<T> = args.iter().map(|a| T::from_f64(*a)).collect();
    let c: [[T; 3]; 3] = core::array::from_fn(|i| core::array::from_fn(|j| v.get(k + 3 * i + j).copied().unwrap_or(T::ZERO)));
    let z = v.get(k + 9).copied().unwrap_or(T::ZERO);
    let first = if matches!(function, 41 | 42 | 10) { "level" } else { "period" };
    let tail: &[&str] = if five { &["rate", "threshold", "scale", "shape", "cov", "z"] } else { &["loc", "scale", "shape", "cov", "z"] };
    let n: Vec<&str> = [first].iter().chain(tail).copied().chain(["out"]).collect();
    let n = if k == 3 { &M3[..] } else if k == 1 { &["shape", "out"][..] } else if function == 10 { &["level", "threshold", "scale", "shape", "out"][..] } else { &n[..] };
    match (function, v.as_slice()) {
        (29, [a, b, d]) => push(out, lm(core(lmoments::gev_l_moments(*a, *b, *d), n)?)),
        (30, [a, b, d]) => push(out, lm(core(lmoments::gpd_l_moments(*a, *b, *d), n)?)),
        (39, [a]) => push(out, [core(lmoments::gev_l_kurtosis(*a), n)?]),
        (40, [a]) => push(out, [core(lmoments::gpd_l_kurtosis(*a), n)?]),
        (10, [a, b, d, e]) => push(out, [core(threshold::gpd_mean_excess(*a, *b, *d, *e), n)?]),
        (8, [p, a, b, d]) => push(out, [core(return_level::gev_return_level(*p, *a, *b, *d), n)?]),
        (11, [p, a, b, d]) => push(out, core(return_level::gev_return_level_gradient(*p, *a, *b, *d), n)?),
        (12, [p, a, b, d, ..]) => push(out, [core(return_level::gev_return_level_variance(*p, *a, *b, *d, &c), n)?]),
        (41, [p, a, b, d]) => push(out, [core(return_level::gev_return_period(*p, *a, *b, *d), n)?]),
        (43, [p, a, b, d, ..]) => push(out, core(return_level::gev_return_level_interval(*p, *a, *b, *d, &c, z), n)?),
        (9, [p, r, t, b, d]) => push(out, [core(return_level::gpd_return_level(*p, *r, *t, *b, *d), n)?]),
        (13, [p, r, t, b, d]) => push(out, core(return_level::gpd_return_level_gradient(*p, *r, *t, *b, *d), n)?),
        (14, [p, r, t, b, d, ..]) => push(out, [core(return_level::gpd_return_level_variance(*p, *r, *t, *b, *d, &c), n)?]),
        (42, [p, r, t, b, d]) => push(out, [core(return_level::gpd_return_period(*p, *r, *t, *b, *d), n)?]),
        (44, [p, r, t, b, d, ..]) => push(out, core(return_level::gpd_return_level_interval(*p, *r, *t, *b, *d, &c, z), n)?),
        _ => return Err(WRONG),
    }
    Ok(())
}
/// The data calls of sample L-moments, fits and threshold tools (numbers 0 to 3, 7, 45 to 50).
fn call_stat<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let lead_n = match function { 0 | 1 | 3 => 0, 45 | 46 => 2, _ => 1 };
    let (sc, d) = args.split_at_checked(lead_n).map(|(h, r)| (h, r.iter().map(|v| T::from_f64(*v)).collect::<Vec<T>>())).ok_or(WRONG)?;
    let th = sc.first().map_or(T::ZERO, |v| T::from_f64(*v));
    let whole = |v: Option<&f64>| count_of(v.copied().unwrap_or(f64::NAN)).ok_or(Fault::BadCall("count is not a whole number"));
    let n = names(&if lead_n == 0 { vec![] } else if function == 7 || function == 2 || function == 47 { vec!["threshold"] } else if function >= 48 { vec!["k"] } else { vec!["threshold", "run"] });
    match function {
        0 => push(out, lm(core(sample::sample_l_moments(&d), &n)?)),
        1 => push(out, pr(core(pwm_fit::gev_fit_pwm(&d), &n)?)),
        2 => push(out, pr(core(pwm_fit::gpd_fit_pwm(&d, th), &n)?)),
        3 => push(out, pr(core(gev_mle::gev_fit_mle(&d), &n)?)),
        7 => push(out, [core(threshold::mean_excess(&d, th), &n)?]),
        45 => {
            let c = core(threshold::runs_cluster_count(&d, th, whole(sc.get(1))?), &n)?;
            out.push(f64::from(u32::try_from(c).unwrap_or(u32::MAX)));
        }
        46 => push(out, [core(threshold::runs_extremal_index(&d, th, whole(sc.get(1))?), &n)?]),
        47 => push(out, [core(threshold::intervals_extremal_index(&d, th), &n)?]),
        48 => push(out, [core(threshold::hill_estimator(&d, whole(sc.first())?), &n)?]),
        49 => push(out, [core(threshold::moment_estimator(&d, whole(sc.first())?), &n)?]),
        _ => push(out, [core(threshold::pickands_estimator(&d, whole(sc.first())?), &n)?]),
    }
    Ok(())
}
/// Calls function `function`; no formula lives here. Scalars come first, a data slice is the rest.
///
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown or not yet added number or too many values;
/// `Fault::Core` when the core function fails.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    match function {
        4 => {
            let ([th], d) = lead::<T, 1>(args)?;
            let p: Params<T> = core(gpd_mle::gpd_fit_mle(&d, th), &names(&["threshold"]))?;
            push(out, [p.loc, p.scale, p.shape]);
        }
        5 | 6 => {
            let ([x, y, z], d) = lead::<T, 3>(args)?;
            let f: Sample3<T> = if function == 5 { likelihood::gev_log_likelihood } else { likelihood::gpd_log_likelihood };
            let n = names(&[if function == 5 { "loc" } else { "threshold" }, "scale", "shape"]);
            push(out, [core(f(&d, x, y, z), &n)?]);
        }
        15..=24 => {
            let fs: [Fn4<T>; 10] = [gev::gev_pdf, gev::gev_ln_pdf, gev::gev_cdf, gev::gev_sf, gev::gev_quantile,
                gpd::gpd_pdf, gpd::gpd_ln_pdf, gpd::gpd_cdf, gpd::gpd_sf, gpd::gpd_quantile];
            let [w, x, y, z] = exact::<T, 4>(args)?;
            let f = fs.get(usize::try_from(function - 15).unwrap_or(99)).ok_or(WRONG)?;
            let n = if function % 5 == 4 { &P4 } else { &X4 };
            push(out, [core(f(w, x, y, z), n)?]);
        }
        25..=28 => {
            let fs: [Fn3<T>; 4] = [moments::gev_mean, moments::gev_variance, moments::gpd_mean, moments::gpd_variance];
            let [x, y, z] = exact::<T, 3>(args)?;
            let f = fs.get(usize::try_from(function - 25).unwrap_or(99)).ok_or(WRONG)?;
            push(out, [core(f(x, y, z), &M3)?]);
        }
        31..=38 => call_data::<T>(function, args, out)?,
        0..=3 | 7 | 45..=50 => call_stat::<T>(function, args, out)?,
        8..=14 | 29 | 30 | 39..=44 => call_scalar::<T>(function, args, out)?,
        _ => return Err(Fault::BadCall("unknown function number")),
    }
    Ok(())
}
type Prop<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;
type Pf<T, const N: usize> = fn([T; N], [T; N], Option<&[[f64; N]; N]>) -> Result<Propagated<T, N>, UncertainError>;
type Pm<T, const N: usize> = fn([T; N], [T; N], Option<&[[f64; N]; N]>) -> Result<[Prop<T, N>; 3], UncertainError>;
fn unc<R>(result: Result<R, UncertainError>, names: &[&str]) -> Result<R, Fault> {
    result.map_err(|e| match e {
        UncertainError::BadStdDev { .. } => Fault::Measured(1, "std_dev", "std_dev is negative, infinite or NaN"),
        UncertainError::BadCorrelation { reason } => Fault::Measured(1, "correlation", reason),
        UncertainError::Unavailable(u) => Fault::Measured(2, "", u.reason),
        UncertainError::Plain(e) => Fault::Core(fault_of(&e, names)),
        _ => Fault::Measured(6, "", ""),
    })
}
/// Splits `N` values and `N` standard deviations (all values first).
fn split<T: Float, const N: usize>(args: &[f64]) -> Result<([T; N], [T; N]), Fault> {
    if args.len() != 2 * N {
        return Err(WRONG);
    }
    let at = |i: usize| T::from_f64(args.get(i).copied().unwrap_or(0.0));
    Ok((core::array::from_fn(at), core::array::from_fn(|i| at(N + i))))
}
/// Adds `text` and a zero byte to the text buffer; returns its offset.
fn put(texts: &mut Vec<u8>, text: &str) -> f64 {
    let at = texts.len();
    texts.extend_from_slice(text.as_bytes());
    texts.push(0);
    f64::from(u32::try_from(at).unwrap_or(0))
}
/// Per output: available (1 or 0), value, `std_dev`, text offset (-1: none), then `N` gradient values.
fn emit<T: Float, const N: usize>(fields: &[Prop<T, N>], out: &mut Vec<f64>, texts: &mut Vec<u8>) -> Result<(), Fault> {
    let mut reason = None;
    for field in fields {
        match field {
            Ok(p) => {
                let at = p.output.warning.map_or(-1.0, |w| put(texts, w.input));
                out.extend([1.0, p.output.value.to_f64(), p.output.std_dev.to_f64(), at]);
                out.extend(p.gradient.iter().map(|g| g.to_f64()));
            }
            Err(u) => {
                reason = reason.or(Some(u.reason));
                out.extend([0.0, f64::NAN, f64::NAN, put(texts, u.reason)]);
                out.extend([f64::NAN; N]);
            }
        }
    }
    if fields.iter().all(Result::is_err) {
        return Err(Fault::Measured(2, "", reason.unwrap_or("no output is available")));
    }
    Ok(())
}
fn one_u<T: Float, const N: usize>(f: Pf<T, N>, args: &[f64], names: &[&str], out: &mut Vec<f64>, texts: &mut Vec<u8>) -> Result<(), Fault> {
    let (v, s) = split::<T, N>(args)?;
    emit(&[Ok(unc(f(v, s, None), names)?)], out, texts)
}
fn many_u<T: Float, const N: usize>(f: Pm<T, N>, args: &[f64], names: &[&str], out: &mut Vec<f64>, texts: &mut Vec<u8>) -> Result<(), Fault> {
    let (v, s) = split::<T, N>(args)?;
    emit(&unc(f(v, s, None), names)?, out, texts)
}
const GREEK: [&str; 5] = ["x", "loc", "scale", "shape", "out"];
const PROB: [&str; 5] = ["p", "loc", "scale", "shape", "out"];
const FIVE: [&str; 6] = ["period", "rate", "threshold", "scale", "shape", "out"];
const FOUR: [&str; 5] = ["period", "loc", "scale", "shape", "out"];
const PERIOD: [&str; 5] = ["level", "loc", "scale", "shape", "out"];
const PERIOD5: [&str; 6] = ["level", "rate", "threshold", "scale", "shape", "out"];
const EXCESS: [&str; 5] = ["level", "threshold", "scale", "shape", "out"];
/// The measured call of the in-scope functions: `N` values, then `N` standard deviations.
///
/// # Errors
/// A [`Fault`] for a wrong count, a bad deviation, an unavailable result or a core error.
pub fn call_u<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>, texts: &mut Vec<u8>) -> Result<(), Fault> {
    use ricemath_extreme as r;
    out.clear();
    texts.clear();
    let (o, t) = (out, texts);
    match function {
        15..=24 => {
            let fs: [Pf<T, 4>; 10] = [r::gev_pdf_propagate, r::gev_ln_pdf_propagate, r::gev_cdf_propagate,
                r::gev_sf_propagate, r::gev_quantile_propagate, r::gpd_pdf_propagate, r::gpd_ln_pdf_propagate,
                r::gpd_cdf_propagate, r::gpd_sf_propagate, r::gpd_quantile_propagate];
            let f = fs.get(usize::try_from(function - 15).unwrap_or(99)).ok_or(WRONG)?;
            one_u(*f, args, if function % 5 == 4 { &PROB } else { &GREEK }, o, t)
        }
        25 => one_u::<T, 3>(r::gev_mean_propagate, args, &M3, o, t),
        26 => one_u::<T, 3>(r::gev_variance_propagate, args, &M3, o, t),
        27 => one_u::<T, 3>(r::gpd_mean_propagate, args, &M3, o, t),
        28 => one_u::<T, 3>(r::gpd_variance_propagate, args, &M3, o, t),
        29 => many_u::<T, 3>(r::gev_l_moments_propagate, args, &M3, o, t),
        30 => many_u::<T, 3>(r::gpd_l_moments_propagate, args, &M3, o, t),
        39 => one_u::<T, 1>(r::gev_l_kurtosis_propagate, args, &["shape", "out"], o, t),
        40 => one_u::<T, 1>(r::gpd_l_kurtosis_propagate, args, &["shape", "out"], o, t),
        8 => one_u::<T, 4>(r::gev_return_level_propagate, args, &FOUR, o, t),
        9 => one_u::<T, 5>(r::gpd_return_level_propagate, args, &FIVE, o, t),
        10 => one_u::<T, 4>(r::gpd_mean_excess_propagate, args, &EXCESS, o, t),
        11 => many_u::<T, 4>(r::gev_return_level_gradient_propagate, args, &FOUR, o, t),
        13 => many_u::<T, 5>(r::gpd_return_level_gradient_propagate, args, &FIVE, o, t),
        41 => one_u::<T, 4>(r::gev_return_period_propagate, args, &PERIOD, o, t),
        42 => one_u::<T, 5>(r::gpd_return_period_propagate, args, &PERIOD5, o, t),
        _ => Err(Fault::BadCall("function has no measured form")),
    }
}
struct State { args: Vec<f64>, result: Vec<f64>, texts: Vec<u8>, detail: RmExtremeErrorDetail }
const fn empty_detail() -> RmExtremeErrorDetail {
    RmExtremeErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
        found_value: 0.0, field: [0; 32], reason: [0; 128] }
}
std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), texts: Vec::new(), detail: empty_detail() })
    };
}
fn address<T>(pointer: *const T) -> u32 { u32::try_from(pointer.addr()).unwrap_or(0) }
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let State { args, result, detail, .. } = &mut *state;
        let status = match call::<T>(function, args, result) {
            Ok(()) => {
                *detail = empty_detail();
                0
            }
            Err(Fault::BadCall(reason)) => {
                *detail = empty_detail();
                detail.code = RM_EXTREME_WASM_BAD_CALL;
                for (dst, byte) in detail.reason.iter_mut().zip(reason.bytes().take(127)) {
                    *dst = core::ffi::c_char::from_ne_bytes([byte]);
                }
                RM_EXTREME_WASM_BAD_CALL
            }
            Err(Fault::Core(fault)) => {
                *detail = fault.detail();
                detail.code
            }
            Err(Fault::Measured(code, field, reason)) => {
                *detail = text_detail(code, field, reason);
                code
            }
        };
        if status != 0 {
            result.clear();
        }
        status
    })
}
fn run_u<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let State { args, result, texts, detail } = &mut *state;
        let status = match call_u::<T>(function, args, result, texts) {
            Ok(()) => {
                *detail = empty_detail();
                0
            }
            Err(fault) => {
                *detail = match fault {
                    Fault::Core(c) => c.detail(),
                    Fault::BadCall(reason) => text_detail(RM_EXTREME_WASM_BAD_CALL, "", reason),
                    Fault::Measured(code, field, reason) => text_detail(code, field, reason),
                };
                detail.code
            }
        };
        if status != 0 {
            result.clear();
        }
        status
    })
}
fn text_detail(code: i32, field: &str, reason: &str) -> RmExtremeErrorDetail {
    let mut detail = empty_detail();
    detail.code = code;
    for (dst, byte) in detail.field.iter_mut().zip(field.bytes().take(31)) {
        *dst = core::ffi::c_char::from_ne_bytes([byte]);
    }
    for (dst, byte) in detail.reason.iter_mut().zip(reason.bytes().take(127)) {
        *dst = core::ffi::c_char::from_ne_bytes([byte]);
    }
    detail
}
/// Calls the measured form of function `function` (`f64`); the list holds the values, then the standard deviations.
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_call_u(function: u32) -> i32 { run_u::<f64>(function) }
/// As `rm_extreme_wasm_call_u` with each argument rounded to `f32`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_call_u_f32(function: u32) -> i32 { run_u::<f32>(function) }
/// The address of the text buffer (zero-terminated texts that the measured result points to).
#[must_use] #[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_text_ptr() -> u32 { STATE.with(|cell| address(cell.borrow().texts.as_ptr())) }
/// Sizes the argument list to `count` zeros; returns its address, 0 when too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_args(count: u32) -> u32 {
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    if count > MAX_VALUES {
        return 0;
    }
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.args.clear();
        state.args.resize(count, 0.0);
        address(state.args.as_ptr())
    })
}
/// Calls function `function` on the argument list in `f64`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_call(function: u32) -> i32 { run::<f64>(function) }
/// Calls function `function` with each argument rounded to `f32`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_call_f32(function: u32) -> i32 { run::<f32>(function) }
/// Address of the result list.
#[must_use] #[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_result_ptr() -> u32 { STATE.with(|cell| address(cell.borrow().result.as_ptr())) }
/// Length of the result list.
#[must_use] #[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_result_len() -> u32 {
    STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(0))
}
/// Address of the error record of the last call.
#[must_use] #[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_error_ptr() -> u32 { STATE.with(|cell| address(&raw const cell.borrow().detail)) }
/// Number of function numbers.
#[must_use] #[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0) }
/// Address of the NUL-terminated name of a function.
#[must_use] #[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_function_name(function: u32) -> u32 {
    let name = usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i));
    address(name.map_or(c"unknown", |n| n).as_ptr())
}
/// Address of the NUL-terminated name of a status.
#[must_use] #[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_status_name(status: i32) -> u32 {
    if status == RM_EXTREME_WASM_BAD_CALL {
        return address(c"bad_call".as_ptr());
    }
    address(ricemath_extreme_capi::rm_extreme_error_kind_name(status))
}
/// Address of the NUL-terminated version of the core crate.
#[must_use] #[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_version() -> u32 { address(ricemath_extreme_capi::rm_extreme_version()) }
#[cfg(test)]
mod tests {
    use super::*;
    const DATA: [f64; 8] = [0.5, 1.25, 0.75, 2.5, 1.5, 0.25, 3.0, 1.75];
    fn ok<R>(r: Result<R, Error>) -> R { r.unwrap_or_else(|e| panic!("{e:?}")) }
    /// Runs through the exports; returns the status and the result list.
    fn exported<T: Float>(function: u32, args: &[f64]) -> (i32, Vec<f64>) {
        let _ = rm_extreme_wasm_args(u32::try_from(args.len()).unwrap_or(0));
        STATE.with(|c| c.borrow_mut().args.copy_from_slice(args));
        let status = if size_of::<T>() == 8 { rm_extreme_wasm_call(function) } else { rm_extreme_wasm_call_f32(function) };
        (status, STATE.with(|c| c.borrow().result.clone()))
    }
    fn same<T: Float>(function: u32, args: &[f64], expected: &[T]) {
        let (status, result) = exported::<T>(function, args);
        let want: Vec<u64> = expected.iter().map(|x| x.to_f64().to_bits()).collect();
        let got: Vec<u64> = result.iter().map(|x| x.to_bits()).collect();
        assert_eq!((status, got), (0, want), "function {function}");
    }
    fn every_function<T: Float>() {
        let t = T::from_f64;
        let four: [(u32, Fn4<T>); 10] = [(15, gev::gev_pdf), (16, gev::gev_ln_pdf), (17, gev::gev_cdf),
            (18, gev::gev_sf), (19, gev::gev_quantile), (20, gpd::gpd_pdf), (21, gpd::gpd_ln_pdf),
            (22, gpd::gpd_cdf), (23, gpd::gpd_sf), (24, gpd::gpd_quantile)];
        for (n, f) in four { same::<T>(n, &[0.6, 0.0, 1.5, 0.2], &[ok(f(t(0.6), t(0.0), t(1.5), t(0.2)))]); }
        let three: [(u32, Fn3<T>); 4] = [(25, moments::gev_mean), (26, moments::gev_variance),
            (27, moments::gpd_mean), (28, moments::gpd_variance)];
        for (n, f) in three { same::<T>(n, &[0.5, 1.5, 0.2], &[ok(f(t(0.5), t(1.5), t(0.2)))]); }
        every_data_function::<T>();
    }
    fn every_data_function<T: Float>() {
        let t = T::from_f64;
        let d: Vec<T> = DATA.iter().map(|x| t(*x)).collect();
        let with = |lead: &[f64]| [lead, &DATA[..]].concat();
        let (l3, g3) = ([0.5, 1.5, 0.2], [0.1, 1.5, 0.2]);
        let (a, b, c, th) = (t(0.5), t(1.5), t(0.2), t(0.1));
        same::<T>(5, &with(&l3), &[ok(likelihood::gev_log_likelihood(&d, a, b, c))]);
        same::<T>(6, &with(&g3), &[ok(likelihood::gpd_log_likelihood(&d, th, b, c))]);
        let p = ok(gpd_mle::gpd_fit_mle(&d, th));
        same::<T>(4, &with(&[0.1]), &[p.loc, p.scale, p.shape]);
        same::<T>(31, &with(&[0.1, 0.2]), &ok(gpd_mle::gpd_profile_log_likelihood(&d, th, c)));
        let q = |i: i32| ok(gpd::gpd_quantile::<f64>((f64::from(i) + 0.5) / 40.0, 0.0, 1.0, 0.3));
        let heavy: Vec<f64> = (0..40).map(q).collect();
        let h: Vec<T> = heavy.iter().map(|x| t(*x)).collect();
        let want = ok(gpd_mle::gpd_shape_profile_interval(&h, t(0.0), t(3.84)));
        same::<T>(32, &[&[0.0, 3.84][..], &heavy[..]].concat(), &want);
        let r = likelihood::gev_r_largest_log_likelihood(&d[4..], 2, a, b, c);
        same::<T>(33, &[&[2.0, 0.5, 1.5, 0.2][..], &DATA[4..]].concat(), &[ok(r)]);
        let pp = likelihood::point_process_log_likelihood(&d, th, t(4.0), a, b, c);
        same::<T>(34, &with(&[0.1, 4.0, 0.5, 1.5, 0.2]), &[ok(pp)]);
        same::<T>(35, &with(&l3), &ok(likelihood::gev_score(&d, a, b, c)));
        same::<T>(36, &with(&l3), &ok(likelihood::gev_observed_information(&d, a, b, c)).concat());
        same::<T>(37, &with(&g3), &ok(likelihood::gpd_score(&d, th, b, c)));
        same::<T>(38, &with(&g3), &ok(likelihood::gpd_observed_information(&d, th, b, c)).concat());
    }
    #[test] fn each_function_gives_the_core_bits() {
        every_function::<f64>(); every_function::<f32>();
    }
    #[test] fn core_errors_give_the_c_code_and_field() {
        let bad = [0.5, 0.0, -1.0, 0.2];
        let cases = [(15, bad.to_vec(), 3), (20, bad.to_vec(), 3), (25, bad[1..].to_vec(), 2)];
        for (n, args, k) in cases.into_iter().chain([(5, [&bad[1..], &DATA[..]].concat(), 4)]) {
            let (status, result) = exported::<f64>(n, &args);
            assert_eq!((status, result.len()), (1 + 256 * k, 0), "function {n}");
            let field = STATE.with(|c| c.borrow().detail.field);
            assert_eq!(field[..6].iter().map(|c| c.to_ne_bytes()[0]).collect::<Vec<_>>(), b"scale\0");
        }
    }
    /// Runs the measured export; returns the status and the result list.
    fn measured<T: Float>(function: u32, args: &[f64]) -> (i32, Vec<f64>) {
        let _ = rm_extreme_wasm_args(u32::try_from(args.len()).unwrap_or(0));
        STATE.with(|c| c.borrow_mut().args.copy_from_slice(args));
        let status = if size_of::<T>() == 8 { rm_extreme_wasm_call_u(function) } else { rm_extreme_wasm_call_u_f32(function) };
        (status, STATE.with(|c| c.borrow().result.clone()))
    }
    #[test] fn measured_nominal_bits_equal_the_plain_result_and_exact_inputs_give_zero() {
        for (function, plain) in [(15_u32, vec![0.5, 0.0, 1.0, 0.2]), (25, vec![0.0, 1.0, 0.2]), (8, vec![100.0, 0.0, 1.0, 0.1])] {
            let n = plain.len();
            let (status, want) = exported::<f64>(function, &plain);
            assert_eq!((status, want.len()), (0, 1));
            let (status, got) = measured::<f64>(function, &[plain.clone(), vec![0.01; n]].concat());
            assert_eq!((status, got.len(), got[0], got[1].to_bits()), (0, 4 + n, 1.0, want[0].to_bits()));
            let (_, exact) = measured::<f64>(function, &[plain.clone(), vec![0.0; n]].concat());
            assert_eq!(exact[2], 0.0);
        }
    }
    #[test] fn measured_errors_name_the_deviation_and_the_core_input() {
        let (status, result) = measured::<f64>(15, &[0.5, 0.0, 1.0, 0.2, 0.0, -1.0, 0.0, 0.0]);
        assert_eq!((status, result.len()), (1, 0));
        let field = STATE.with(|c| c.borrow().detail.field);
        assert_eq!(field[..8].iter().map(|c| c.to_ne_bytes()[0]).collect::<Vec<_>>(), b"std_dev\0");
        let (status, _) = measured::<f64>(15, &[0.5, 0.0, -1.0, 0.2, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(status, 1 + 256 * 3);
        assert_eq!(measured::<f64>(15, &[1.0; 3]).0, RM_EXTREME_WASM_BAD_CALL);
        assert_eq!(measured::<f64>(5, &[1.0; 8]).0, RM_EXTREME_WASM_BAD_CALL);
    }
    #[test] fn a_wrong_call_gives_100_and_an_empty_result() {
        let wrong = [(15, vec![1.0, 2.0]), (25, vec![1.0; 4]), (99, vec![]), (51, vec![])];
        for (n, args) in wrong.into_iter().chain([(33, vec![0.5, 0.0, 1.0, 0.2])]) {
            assert_eq!(exported::<f64>(n, &args), (100, vec![]), "function {n}");
            assert_eq!(exported::<f32>(n, &args), (100, vec![]));
        }
        let (mut out, big) = (vec![1.0], vec![0.0; MAX_VALUES + 1]);
        assert!(matches!(call::<f64>(15, &big, &mut out), Err(Fault::BadCall(_))) && out.is_empty());
        assert_eq!(rm_extreme_wasm_args(u32::MAX), 0);
    }
    fn every_new_function<T: Float>() {
        let t = T::from_f64;
        let d: Vec<T> = DATA.iter().map(|x| t(*x)).collect();
        let sorted = { let mut s = d.clone(); s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal)); s };
        let sd: Vec<f64> = { let mut s = DATA.to_vec(); s.sort_by(f64::total_cmp); s };
        let (a, b, c, p, r, th) = (t(0.5), t(1.5), t(0.2), t(50.0), t(0.1), t(0.3));
        let cv = [[t(0.1), t(0.0), t(0.0)], [t(0.0), t(0.2), t(0.01)], [t(0.0), t(0.01), t(0.05)]];
        let cf: Vec<f64> = [0.1, 0.0, 0.0, 0.0, 0.2, 0.01, 0.0, 0.01, 0.05].to_vec();
        let l3 = [0.5, 1.5, 0.2];
        let g5 = [50.0, 0.1, 0.3, 1.5, 0.2];
        let sdw = |lead: &[f64]| [lead, &sd[..]].concat();
        same::<T>(0, &sd, &lm(ok(sample::sample_l_moments(&sorted))));
        same::<T>(1, &sd, &pr(ok(pwm_fit::gev_fit_pwm(&sorted))));
        same::<T>(2, &sdw(&[0.1]), &pr(ok(pwm_fit::gpd_fit_pwm(&sorted, r))));
        same::<T>(3, &DATA, &pr(ok(gev_mle::gev_fit_mle(&d))));
        same::<T>(7, &[&[0.1][..], &DATA[..]].concat(), &[ok(threshold::mean_excess(&d, r))]);
        same::<T>(8, &[50.0, 0.5, 1.5, 0.2], &[ok(return_level::gev_return_level(p, a, b, c))]);
        same::<T>(9, &g5, &[ok(return_level::gpd_return_level(p, r, th, b, c))]);
        same::<T>(10, &[1.0, 0.3, 1.5, 0.2], &[ok(threshold::gpd_mean_excess(t(1.0), th, b, c))]);
        same::<T>(11, &[50.0, 0.5, 1.5, 0.2], &ok(return_level::gev_return_level_gradient(p, a, b, c)));
        same::<T>(12, &[&[50.0, 0.5, 1.5, 0.2][..], &cf[..]].concat(), &[ok(return_level::gev_return_level_variance(p, a, b, c, &cv))]);
        same::<T>(13, &g5, &ok(return_level::gpd_return_level_gradient(p, r, th, b, c)));
        same::<T>(14, &[&g5[..], &cf[..]].concat(), &[ok(return_level::gpd_return_level_variance(p, r, th, b, c, &cv))]);
        same::<T>(29, &l3, &lm(ok(lmoments::gev_l_moments(a, b, c))));
        same::<T>(30, &l3, &lm(ok(lmoments::gpd_l_moments(a, b, c))));
        same::<T>(39, &[0.2], &[ok(lmoments::gev_l_kurtosis(c))]);
        same::<T>(40, &[0.2], &[ok(lmoments::gpd_l_kurtosis(c))]);
        same::<T>(41, &[2.0, 0.5, 1.5, 0.2], &[ok(return_level::gev_return_period(t(2.0), a, b, c))]);
        same::<T>(42, &[2.0, 0.1, 0.3, 1.5, 0.2], &[ok(return_level::gpd_return_period(t(2.0), r, th, b, c))]);
        same::<T>(43, &[&[50.0, 0.5, 1.5, 0.2][..], &cf[..], &[1.96]].concat(), &ok(return_level::gev_return_level_interval(p, a, b, c, &cv, t(1.96))));
        same::<T>(44, &[&g5[..], &cf[..], &[1.96]].concat(), &ok(return_level::gpd_return_level_interval(p, r, th, b, c, &cv, t(1.96))));
        let cl = ok(threshold::runs_cluster_count(&d, t(1.0), 1));
        same::<T>(45, &[&[1.0, 1.0][..], &DATA[..]].concat(), &[T::from_f64(f64::from(u32::try_from(cl).unwrap_or(0)))]);
        same::<T>(46, &[&[1.0, 1.0][..], &DATA[..]].concat(), &[ok(threshold::runs_extremal_index(&d, t(1.0), 1))]);
        same::<T>(47, &[&[1.0][..], &DATA[..]].concat(), &[ok(threshold::intervals_extremal_index(&d, t(1.0)))]);
        same::<T>(48, &sdw(&[3.0]), &[ok(threshold::hill_estimator(&sorted, 3))]);
        same::<T>(49, &sdw(&[3.0]), &[ok(threshold::moment_estimator(&sorted, 3))]);
        same::<T>(50, &sdw(&[2.0]), &[ok(threshold::pickands_estimator(&sorted, 2))]);
    }
    #[test] fn each_new_function_gives_the_core_bits() {
        every_new_function::<f64>(); every_new_function::<f32>();
    }
    #[test] fn new_core_errors_give_the_c_code_and_detail() {
        let (s, r) = exported::<f64>(8, &[0.5, 0.5, 1.5, 0.2]);
        assert_eq!((s, r.len()), (257, 0));
        let field = STATE.with(|c| c.borrow().detail.field);
        assert_eq!(field[..7].iter().map(|c| c.to_ne_bytes()[0]).collect::<Vec<_>>(), b"period\0");
        assert_eq!(exported::<f64>(29, &[0.5, -1.0, 0.2]).0, 1 + 256 * 2);
        assert_eq!(exported::<f64>(39, &[2.0]).1.len(), 0);
        assert_ne!(exported::<f64>(1, &[1.0, 1.0, 1.0]).0, 0);
        assert_ne!(exported::<f64>(7, &[f64::NAN, 1.0]).0, 0);
    }
    #[test] fn a_new_wrong_count_gives_100_and_an_empty_result() {
        for (n, args) in [(8, vec![1.0; 3]), (12, vec![1.0; 12]), (44, vec![1.0; 14]), (29, vec![]), (39, vec![0.1, 0.2]),
            (48, vec![]), (45, vec![1.0]), (48, vec![0.5, 1.0, 2.0])] {
            assert_eq!(exported::<f64>(n, &args), (100, vec![]), "function {n}");
            assert_eq!(exported::<f32>(n, &args), (100, vec![]));
        }
    }
    #[test] fn function_names_count_the_c_exports() {
        let source = include_str!("../../capi/src/lib.rs");
        let lines: Vec<&str> = source.lines()
            .filter(|l| l.contains("! { \"The ") && l.contains(".\", rm_extreme_")).collect();
        assert_eq!(lines.len(), FUNCTION_NAMES.len());
        // The last 20 export lines were appended to the C library after the wasm list was fixed.
        for (line, name) in lines.iter().take(lines.len() - 20).zip(FUNCTION_NAMES) {
            let export = line.split(".\", ").nth(1).and_then(|r| r.split(',').next());
            let want = format!("rm_extreme_{}", name.to_str().unwrap_or(""));
            assert_eq!(export, Some(want.as_str()));
        }
        assert_eq!(rm_extreme_wasm_function_count(), 51);
    }
}
}
pub use abi::*;
