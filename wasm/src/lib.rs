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
/// Names of the functions; the index is the function number.
///
/// Numbers 0 to 30 follow the export lines of the C library; 31 and up are the other core
/// functions in the order of the modules of the root crate.
pub const FUNCTION_NAMES: [&CStr; 51] = [
    c"sample_l_moments", c"gev_fit_pwm", c"gpd_fit_pwm", c"gev_fit_mle", c"gpd_fit_mle",
    c"gev_log_likelihood", c"gpd_log_likelihood", c"mean_excess", c"gev_return_level",
    c"gpd_return_level", c"gpd_mean_excess", c"gev_return_level_gradient",
    c"gev_return_level_variance", c"gpd_return_level_gradient", c"gpd_return_level_variance",
    c"gev_pdf", c"gev_ln_pdf", c"gev_cdf", c"gev_sf", c"gev_quantile", c"gpd_pdf",
    c"gpd_ln_pdf", c"gpd_cdf", c"gpd_sf", c"gpd_quantile", c"gev_mean", c"gev_variance",
    c"gpd_mean", c"gpd_variance", c"gev_l_moments", c"gpd_l_moments",
    c"gpd_profile_log_likelihood", c"gpd_shape_profile_interval",
    c"gev_r_largest_log_likelihood", c"point_process_log_likelihood", c"gev_score",
    c"gev_observed_information", c"gpd_score", c"gpd_observed_information", c"gev_l_kurtosis",
    c"gpd_l_kurtosis", c"gev_return_period", c"gpd_return_period",
    c"gev_return_level_interval", c"gpd_return_level_interval", c"runs_cluster_count",
    c"runs_extremal_index", c"intervals_extremal_index", c"hill_estimator",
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

fn scalar4<T: Float>(a: &[f64], o: &mut Vec<f64>, f: Fn4<T>, n: &[&str]) -> Result<(), Fault> {
    let [w, x, y, z] = exact::<T, 4>(a)?;
    push(o, [core(f(w, x, y, z), n)?]);
    Ok(())
}
fn scalar3<T: Float>(a: &[f64], o: &mut Vec<f64>, f: Fn3<T>) -> Result<(), Fault> {
    let [x, y, z] = exact::<T, 3>(a)?;
    push(o, [core(f(x, y, z), &M3)?]);
    Ok(())
}
type Sample3<T> = fn(&[T], T, T, T) -> Result<T, Error>;
fn sample3<T: Float>(a: &[f64], o: &mut Vec<f64>, f: Sample3<T>, n: &[&str]) -> Result<(), Fault> {
    let ([x, y, z], data) = lead::<T, 3>(a)?;
    push(o, [core(f(&data, x, y, z), n)?]);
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
    let d = ["data", "data_len"];
    let names = |tail: &[&'static str]| -> Vec<&'static str> {
        d.iter().chain(tail).copied().chain(["out"]).collect()
    };
    match function {
        4 => {
            let ([threshold], data) = lead::<T, 1>(args)?;
            let p: Params<T> = core(gpd_mle::gpd_fit_mle(&data, threshold), &names(&["threshold"]))?;
            push(out, [p.loc, p.scale, p.shape]);
        }
        5 => sample3(args, out, likelihood::gev_log_likelihood, &names(&["loc", "scale", "shape"]))?,
        6 => sample3(args, out, likelihood::gpd_log_likelihood, &names(&["threshold", "scale", "shape"]))?,
        15 => scalar4(args, out, gev::gev_pdf, &X4)?,
        16 => scalar4(args, out, gev::gev_ln_pdf, &X4)?,
        17 => scalar4(args, out, gev::gev_cdf, &X4)?,
        18 => scalar4(args, out, gev::gev_sf, &X4)?,
        19 => scalar4(args, out, gev::gev_quantile, &P4)?,
        20 => scalar4(args, out, gpd::gpd_pdf, &X4)?,
        21 => scalar4(args, out, gpd::gpd_ln_pdf, &X4)?,
        22 => scalar4(args, out, gpd::gpd_cdf, &X4)?,
        23 => scalar4(args, out, gpd::gpd_sf, &X4)?,
        24 => scalar4(args, out, gpd::gpd_quantile, &P4)?,
        25 => scalar3(args, out, moments::gev_mean)?,
        26 => scalar3(args, out, moments::gev_variance)?,
        27 => scalar3(args, out, moments::gpd_mean)?,
        28 => scalar3(args, out, moments::gpd_variance)?,
        31 | 32 => {
            let ([threshold, last], data) = lead::<T, 2>(args)?;
            let n = names(&["threshold", if function == 31 { "shape" } else { "critical" }]);
            let r = if function == 31 {
                gpd_mle::gpd_profile_log_likelihood(&data, threshold, last)
            } else {
                gpd_mle::gpd_shape_profile_interval(&data, threshold, last)
            };
            push(out, core(r, &n)?);
        }
        33 => {
            let ([r, loc, scale, shape], data) = lead::<f64, 4>(args)?;
            let n = names(&["r", "loc", "scale", "shape"]);
            let r = count_of(r).ok_or(Fault::BadCall("r is not a whole count"))?;
            let (loc, scale, shape) = (T::from_f64(loc), T::from_f64(scale), T::from_f64(shape));
            let data: Vec<T> = data.into_iter().map(T::from_f64).collect();
            push(out, [core(likelihood::gev_r_largest_log_likelihood(&data, r, loc, scale, shape), &n)?]);
        }
        34 => {
            let ([threshold, blocks, loc, scale, shape], data) = lead::<T, 5>(args)?;
            let n = names(&["threshold", "blocks", "loc", "scale", "shape"]);
            let r = likelihood::point_process_log_likelihood(&data, threshold, blocks, loc, scale, shape);
            push(out, [core(r, &n)?]);
        }
        35 | 36 => {
            let ([loc, scale, shape], data) = lead::<T, 3>(args)?;
            let n = names(&["loc", "scale", "shape"]);
            if function == 35 {
                push(out, core(likelihood::gev_score(&data, loc, scale, shape), &n)?);
            } else {
                let m = core(likelihood::gev_observed_information(&data, loc, scale, shape), &n)?;
                push(out, m.into_iter().flatten());
            }
        }
        37 | 38 => {
            let ([threshold, scale, shape], data) = lead::<T, 3>(args)?;
            let n = names(&["threshold", "scale", "shape"]);
            if function == 37 {
                push(out, core(likelihood::gpd_score(&data, threshold, scale, shape), &n)?);
            } else {
                let m = core(likelihood::gpd_observed_information(&data, threshold, scale, shape), &n)?;
                push(out, m.into_iter().flatten());
            }
        }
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
        let State { args, result, detail } = &mut *state;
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
/// Sizes the argument list to `count` zeros and returns its address, or 0 when too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_args(count: u32) -> u32 {
    let Ok(count) = usize::try_from(count) else { return 0 };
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
/// Calls function `function` with the argument list in `f64`; returns the status.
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
/// Number of `f64` values in the result list.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_result_len() -> u32 {
    STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(0))
}
/// Address of the error record (the detail struct of the C library) of the last call.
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
/// Address of the NUL-terminated name of a function; an unknown number gives `unknown`.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_function_name(function: u32) -> u32 {
    let name = usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i));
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
/// Address of the NUL-terminated version of the core crate.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_wasm_version() -> u32 {
    address(ricemath_extreme_capi::rm_extreme_version())
}

#[cfg(test)]
mod tests;
