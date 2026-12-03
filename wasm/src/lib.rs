//! WebAssembly module with a plain C ABI for the extreme value functions.
//!
//! The host writes an argument list, calls one numbered export and reads a result list or an
//! error record. All lists are `f64`; the `f32` call rounds each argument to `f32` first.
//! The module has no import. See `docs/wasm.md` for the ABI.
use core::cell::RefCell;
use core::cmp::Ordering;
use core::ffi::CStr;
use ricemath_extreme::{Error, Float, Params, gev, gpd, gpd_mle, likelihood, moments};
use ricemath_extreme_capi::{Fault as CoreFault, RmExtremeErrorDetail, fault_of};

/// Status of a call that the module itself rejects.
pub const RM_EXTREME_WASM_BAD_CALL: i32 = 100;
/// The most values that an argument list may hold.
pub const MAX_VALUES: usize = 16_777_216;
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
}

const X4: [&str; 5] = ["x", "loc", "scale", "shape", "out"];
const P4: [&str; 5] = ["p", "loc", "scale", "shape", "out"];
const M3: [&str; 4] = ["loc", "scale", "shape", "out"];

fn core<R>(result: Result<R, Error>, names: &[&str]) -> Result<R, Fault> {
    result.map_err(|e| Fault::Core(fault_of(&e, names)))
}
fn exact<T: Float, const N: usize>(args: &[f64]) -> Result<[T; N], Fault> {
    <[f64; N]>::try_from(args)
        .map(|a| a.map(T::from_f64))
        .map_err(|_| Fault::BadCall("wrong argument count"))
}
/// Splits `N` leading scalars from the data that is the rest of the list.
fn lead<T: Float, const N: usize>(args: &[f64]) -> Result<([T; N], Vec<T>), Fault> {
    let bad = || Fault::BadCall("wrong argument count");
    let (head, rest) = args.split_at_checked(N).ok_or_else(bad)?;
    let head = exact::<T, N>(head)?;
    Ok((head, rest.iter().map(|v| T::from_f64(*v)).collect()))
}
fn push<T: Float>(out: &mut Vec<f64>, values: impl IntoIterator<Item = T>) {
    out.extend(values.into_iter().map(Float::to_f64));
}
/// The count `v` as an integer, or `None` when it is not a whole count in range.
fn count_of(v: f64) -> Option<usize> {
    let (mut low, mut high) = (0_u32, 16_777_216_u32);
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
type Fn4<T> = fn(T, T, T, T) -> Result<T, Error>;
type Fn3<T> = fn(T, T, T) -> Result<T, Error>;
type Sample3<T> = fn(&[T], T, T, T) -> Result<T, Error>;

/// Names for `fault_of`: the data pair, then `tail`, then the output.
fn names(tail: &[&'static str]) -> Vec<&'static str> {
    ["data", "data_len"]
        .iter()
        .chain(tail)
        .copied()
        .chain(["out"])
        .collect()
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
            let n = names(&["threshold", "blocks", "loc", "scale", "shape"]);
            push(out, [core(v, &n)?]);
        }
        35 | 36 => {
            let ([loc, scale, shape], d) = lead::<T, 3>(args)?;
            let n = names(&["loc", "scale", "shape"]);
            if function == 35 {
                push(out, core(likelihood::gev_score(&d, loc, scale, shape), &n)?);
            } else {
                let m = likelihood::gev_observed_information(&d, loc, scale, shape);
                push(out, core(m, &n)?.into_iter().flatten());
            }
        }
        37 | 38 => {
            let ([th, scale, shape], d) = lead::<T, 3>(args)?;
            let n = names(&["threshold", "scale", "shape"]);
            if function == 37 {
                push(out, core(likelihood::gpd_score(&d, th, scale, shape), &n)?);
            } else {
                let m = likelihood::gpd_observed_information(&d, th, scale, shape);
                push(out, core(m, &n)?.into_iter().flatten());
            }
        }
        _ => return Err(Fault::BadCall("unknown function number")),
    }
    Ok(())
}

/// Calls the function with the number `function`; no formula lives here.
///
/// Leading scalars come in the parameter order of the Rust function; a data slice is the rest
/// of the list. The result list is cleared first and holds the values in field or row order.
///
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown number, a number that a later part adds or
/// a list above `MAX_VALUES`; `Fault::Core` when the core function fails.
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
            let f: Sample3<T> = if function == 5 {
                likelihood::gev_log_likelihood
            } else {
                likelihood::gpd_log_likelihood
            };
            let n = names(&[
                if function == 5 { "loc" } else { "threshold" },
                "scale",
                "shape",
            ]);
            push(out, [core(f(&d, x, y, z), &n)?]);
        }
        15..=24 => {
            let fs: [Fn4<T>; 10] = [
                gev::gev_pdf,
                gev::gev_ln_pdf,
                gev::gev_cdf,
                gev::gev_sf,
                gev::gev_quantile,
                gpd::gpd_pdf,
                gpd::gpd_ln_pdf,
                gpd::gpd_cdf,
                gpd::gpd_sf,
                gpd::gpd_quantile,
            ];
            let [w, x, y, z] = exact::<T, 4>(args)?;
            let f = fs[usize::try_from(function - 15).unwrap_or(0)];
            let n = if function % 5 == 4 { &P4 } else { &X4 };
            push(out, [core(f(w, x, y, z), n)?]);
        }
        25..=28 => {
            let fs: [Fn3<T>; 4] = [
                moments::gev_mean,
                moments::gev_variance,
                moments::gpd_mean,
                moments::gpd_variance,
            ];
            let [x, y, z] = exact::<T, 3>(args)?;
            let f = fs[usize::try_from(function - 25).unwrap_or(0)];
            push(out, [core(f(x, y, z), &M3)?]);
        }
        31..=38 => call_data::<T>(function, args, out)?,
        0..=50 => return Err(Fault::BadCall("function is not available in this part")),
        _ => return Err(Fault::BadCall("unknown function number")),
    }
    Ok(())
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmExtremeErrorDetail,
}
const fn empty_detail() -> RmExtremeErrorDetail {
    RmExtremeErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: empty_detail() })
    };
}
fn address<T>(pointer: *const T) -> u32 {
    u32::try_from(pointer.addr()).unwrap_or(0)
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let State {
            args,
            result,
            detail,
        } = &mut *state;
        match call::<T>(function, args, result) {
            Ok(()) => {
                *detail = empty_detail();
                0
            }
            Err(Fault::BadCall(reason)) => {
                result.clear();
                *detail = empty_detail();
                detail.code = RM_EXTREME_WASM_BAD_CALL;
                for (dst, byte) in detail.reason.iter_mut().zip(reason.bytes().take(127)) {
                    *dst = core::ffi::c_char::from_ne_bytes([byte]);
                }
                RM_EXTREME_WASM_BAD_CALL
            }
            Err(Fault::Core(fault)) => {
                result.clear();
                *detail = fault.detail();
                detail.code
            }
        }
    })
}
// Exports: see docs/wasm.md.
/// Sizes the argument list to `count` zeros; returns its address, 0 when too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_args(count: u32) -> u32 {
    let Ok(count) = usize::try_from(count) else {
        return 0;
    };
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
pub extern "C" fn rm_extreme_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Calls function `function` with each argument rounded to `f32`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the result list.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_result_ptr() -> u32 {
    STATE.with(|cell| address(cell.borrow().result.as_ptr()))
}
/// Length of the result list.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_result_len() -> u32 {
    STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(0))
}
/// Address of the error record of the last call.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_error_ptr() -> u32 {
    STATE.with(|cell| address(&raw const cell.borrow().detail))
}
/// Number of function numbers.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the NUL-terminated name of a function.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_function_name(function: u32) -> u32 {
    let name = usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i));
    address(name.map_or(c"unknown", |n| n).as_ptr())
}
/// Address of the NUL-terminated name of a status.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_status_name(status: i32) -> u32 {
    if status == RM_EXTREME_WASM_BAD_CALL {
        return address(c"bad_call".as_ptr());
    }
    address(ricemath_extreme_capi::rm_extreme_error_kind_name(status))
}
/// Address of the NUL-terminated version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_version() -> u32 {
    address(ricemath_extreme_capi::rm_extreme_version())
}

#[cfg(test)]
mod tests {
    use super::*;
    const DATA: [f64; 8] = [0.5, 1.25, 0.75, 2.5, 1.5, 0.25, 3.0, 1.75];
    fn ok<R>(r: Result<R, Error>) -> R {
        r.unwrap_or_else(|e| panic!("{e:?}"))
    }
    /// Runs through the exports; returns the status and the result list.
    fn exported<T: Float>(function: u32, args: &[f64]) -> (i32, Vec<f64>) {
        let _ = rm_extreme_wasm_args(u32::try_from(args.len()).unwrap_or(0));
        STATE.with(|c| c.borrow_mut().args.copy_from_slice(args));
        let status = if size_of::<T>() == 8 {
            rm_extreme_wasm_call(function)
        } else {
            rm_extreme_wasm_call_f32(function)
        };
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
        let four: [(u32, Fn4<T>); 10] = [
            (15, gev::gev_pdf),
            (16, gev::gev_ln_pdf),
            (17, gev::gev_cdf),
            (18, gev::gev_sf),
            (19, gev::gev_quantile),
            (20, gpd::gpd_pdf),
            (21, gpd::gpd_ln_pdf),
            (22, gpd::gpd_cdf),
            (23, gpd::gpd_sf),
            (24, gpd::gpd_quantile),
        ];
        for (n, f) in four {
            same::<T>(
                n,
                &[0.6, 0.0, 1.5, 0.2],
                &[ok(f(t(0.6), t(0.0), t(1.5), t(0.2)))],
            );
        }
        let three: [(u32, Fn3<T>); 4] = [
            (25, moments::gev_mean),
            (26, moments::gev_variance),
            (27, moments::gpd_mean),
            (28, moments::gpd_variance),
        ];
        for (n, f) in three {
            same::<T>(n, &[0.5, 1.5, 0.2], &[ok(f(t(0.5), t(1.5), t(0.2)))]);
        }
        every_data_function::<T>();
    }
    fn every_data_function<T: Float>() {
        let t = T::from_f64;
        let d: Vec<T> = DATA.iter().map(|x| t(*x)).collect();
        let with = |lead: &[f64]| [lead, &DATA[..]].concat();
        let (l3, g3) = ([0.5, 1.5, 0.2], [0.1, 1.5, 0.2]);
        let (a, b, c) = (t(0.5), t(1.5), t(0.2));
        let th = t(0.1);
        same::<T>(
            5,
            &with(&l3),
            &[ok(likelihood::gev_log_likelihood(&d, a, b, c))],
        );
        same::<T>(
            6,
            &with(&g3),
            &[ok(likelihood::gpd_log_likelihood(&d, th, b, c))],
        );
        let p = ok(gpd_mle::gpd_fit_mle(&d, th));
        same::<T>(4, &with(&[0.1]), &[p.loc, p.scale, p.shape]);
        same::<T>(
            31,
            &with(&[0.1, 0.2]),
            &ok(gpd_mle::gpd_profile_log_likelihood(&d, th, c)),
        );
        let heavy: Vec<f64> = (0..40)
            .map(|i| {
                ok(gpd::gpd_quantile::<f64>(
                    (f64::from(i) + 0.5) / 40.0,
                    0.0,
                    1.0,
                    0.3,
                ))
            })
            .collect();
        let h: Vec<T> = heavy.iter().map(|x| t(*x)).collect();
        let want = ok(gpd_mle::gpd_shape_profile_interval(&h, t(0.0), t(3.84)));
        same::<T>(32, &[&[0.0, 3.84][..], &heavy[..]].concat(), &want);
        let r = likelihood::gev_r_largest_log_likelihood(&d[4..], 2, a, b, c);
        same::<T>(
            33,
            &[&[2.0, 0.5, 1.5, 0.2][..], &DATA[4..]].concat(),
            &[ok(r)],
        );
        let pp = likelihood::point_process_log_likelihood(&d, th, t(4.0), a, b, c);
        same::<T>(34, &with(&[0.1, 4.0, 0.5, 1.5, 0.2]), &[ok(pp)]);
        same::<T>(35, &with(&l3), &ok(likelihood::gev_score(&d, a, b, c)));
        let m = ok(likelihood::gev_observed_information(&d, a, b, c));
        same::<T>(36, &with(&l3), &m.concat());
        same::<T>(37, &with(&g3), &ok(likelihood::gpd_score(&d, th, b, c)));
        let m = ok(likelihood::gpd_observed_information(&d, th, b, c));
        same::<T>(38, &with(&g3), &m.concat());
    }
    #[test]
    fn each_function_gives_the_core_bits() {
        every_function::<f64>();
        every_function::<f32>();
    }
    #[test]
    fn core_errors_give_the_c_code_and_field() {
        let bad = [0.5, 0.0, -1.0, 0.2];
        let cases = [
            (15, bad.to_vec(), 3),
            (20, bad.to_vec(), 3),
            (25, bad[1..].to_vec(), 2),
        ];
        for (n, args, k) in cases
            .into_iter()
            .chain([(5, [&bad[1..], &DATA[..]].concat(), 4)])
        {
            let (status, result) = exported::<f64>(n, &args);
            assert_eq!((status, result.len()), (1 + 256 * k, 0), "function {n}");
            let field = STATE.with(|c| c.borrow().detail.field);
            assert_eq!(
                field[..6]
                    .iter()
                    .map(|c| c.to_ne_bytes()[0])
                    .collect::<Vec<_>>(),
                b"scale\0"
            );
        }
    }
    #[test]
    fn a_wrong_call_gives_100_and_an_empty_result() {
        let wrong = [
            (15, vec![1.0, 2.0]),
            (25, vec![1.0; 4]),
            (99, vec![]),
            (0, vec![]),
        ];
        for (n, args) in wrong.into_iter().chain([(33, vec![0.5, 0.0, 1.0, 0.2])]) {
            assert_eq!(exported::<f64>(n, &args), (100, vec![]), "function {n}");
            assert_eq!(exported::<f32>(n, &args), (100, vec![]), "function {n}");
        }
        let mut out = vec![1.0];
        let r = call::<f64>(15, &vec![0.0; MAX_VALUES + 1], &mut out);
        assert!(matches!(r, Err(Fault::BadCall(_))) && out.is_empty());
        assert_eq!(rm_extreme_wasm_args(u32::MAX), 0);
    }
    #[test]
    fn function_names_count_the_c_exports() {
        let source = include_str!("../../capi/src/lib.rs");
        let lines: Vec<&str> = source
            .lines()
            .filter(|l| l.contains("! { \"The ") && l.contains(".\", rm_extreme_"))
            .collect();
        assert_eq!(lines.len() + 20, FUNCTION_NAMES.len());
        for (line, name) in lines.iter().zip(FUNCTION_NAMES) {
            let export = line.split(".\", ").nth(1).and_then(|r| r.split(',').next());
            let want = format!("rm_extreme_{}", name.to_str().unwrap_or(""));
            assert_eq!(export, Some(want.as_str()));
        }
        assert_eq!(rm_extreme_wasm_function_count(), 51);
    }
}
