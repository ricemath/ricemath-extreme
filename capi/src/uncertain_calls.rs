//! The measured C calls: `_u` and `_propagate` forms for every function in scope, both precisions.
//! The order in each call is null checks, `std_dev` checks, core call, staging, one write, detail.
use super::uncertain::{RmMeasured, RmMeasuredOut, check_std_dev, note_code, std_dev_fault};
use super::{
    EMPTY_DETAIL, Fault, RM_EXTREME_INVALID_INPUT, RM_EXTREME_NO_VALUE, RM_EXTREME_UNKNOWN_ERROR,
    RmExtremeErrorDetail, code, copy_text, fault_of, finish, not_null, run,
};
use ricemath_extreme::uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError,
};
use ricemath_extreme::{Float, GradientU, LMomentsU};

type Why = Option<(&'static str, &'static str)>;
type Fields<T, const N: usize, const M: usize> = [Result<Propagated<T, N>, Unavailable>; M];

/// Outputs, gradients and the reason of an unavailable output, ready to write at once.
#[derive(Debug)]
pub struct Staged<T, const N: usize, const M: usize> {
    outs: [RmMeasuredOut<T>; M],
    grad: [[T; N]; M],
    why: Why,
}

fn fault_u(e: UncertainError, params: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => {
            let position = params
                .iter()
                .position(|p| *p == input)
                .and_then(|i| i32::try_from(i).ok());
            std_dev_fault(position.unwrap_or(0))
        }
        UncertainError::BadCorrelation { reason } => Fault {
            code: code(RM_EXTREME_INVALID_INPUT, "correlation", params),
            field: "correlation",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_EXTREME_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(e) => fault_of(&e, params),
        _ => Fault {
            code: RM_EXTREME_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

fn lift<T: Float, const N: usize>(f: Field<T>) -> Result<Propagated<T, N>, Unavailable> {
    f.map(|output| Propagated {
        output,
        gradient: [T::ZERO; N],
    })
}

fn measured<T: Float>(m: RmMeasured<T>, params: &[&str]) -> Result<Measured<T>, Fault> {
    Measured::new(m.value, m.std_dev).map_err(|e| fault_u(e.into(), params))
}

fn conv_one_u<T: Float, const N: usize>(
    r: Result<Uncertain<T>, UncertainError>,
    params: &[&str],
) -> Result<Fields<T, N, 1>, Fault> {
    r.map(|u| [lift(Ok(u))]).map_err(|e| fault_u(e, params))
}

fn conv_one_p<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
    params: &[&str],
) -> Result<Fields<T, N, 1>, Fault> {
    r.map(|p| [Ok(p)]).map_err(|e| fault_u(e, params))
}

fn conv_lm_u<T: Float, const N: usize>(
    r: Result<LMomentsU<T>, UncertainError>,
    params: &[&str],
) -> Result<Fields<T, N, 3>, Fault> {
    r.map(|m| [lift(m.l1), lift(m.l2), lift(m.l3)])
        .map_err(|e| fault_u(e, params))
}

fn conv_grad_u<T: Float, const N: usize>(
    r: Result<GradientU<T>, UncertainError>,
    params: &[&str],
) -> Result<Fields<T, N, 3>, Fault> {
    r.map(|m| [lift(m.first), lift(m.scale), lift(m.shape)])
        .map_err(|e| fault_u(e, params))
}

fn conv_many_p<T: Float, const N: usize>(
    r: Result<Fields<T, N, 3>, UncertainError>,
    params: &[&str],
) -> Result<Fields<T, N, 3>, Fault> {
    r.map_err(|e| fault_u(e, params))
}

/// Builds every output and gradient row; fails when no output is available.
fn stage<T: Float, const N: usize, const M: usize>(
    fields: Fields<T, N, M>,
    names: &[&str],
    labels: [&'static str; M],
) -> Result<Staged<T, N, M>, Fault> {
    let unavailable = RmMeasuredOut {
        value: T::NAN,
        std_dev: T::NAN,
        note: note_code(2, None),
    };
    let mut staged = Staged {
        outs: [unavailable; M],
        grad: [[T::NAN; N]; M],
        why: None,
    };
    let mut available = 0_usize;
    let rows = staged.outs.iter_mut().zip(staged.grad.iter_mut());
    for (((out, row), field), label) in rows.zip(fields).zip(labels) {
        match field {
            Ok(p) => {
                available += 1;
                let note = p.output.warning.map_or(0, |w| {
                    let position = names.iter().position(|n| *n == w.input);
                    note_code(1, position.and_then(|i| i32::try_from(i).ok()))
                });
                *out = RmMeasuredOut {
                    value: p.output.value,
                    std_dev: p.output.std_dev,
                    note,
                };
                *row = p.gradient;
            }
            Err(u) => {
                staged.why = staged.why.or(Some((label, u.reason)));
            }
        }
    }
    if available == 0 {
        return Err(Fault {
            code: RM_EXTREME_NO_VALUE,
            field: "",
            reason: staged.why.map_or("no output is available", |(_, r)| r),
        });
    }
    Ok(staged)
}

/// Writes every output once after all checks; a null `grad` skips the gradient.
///
/// # Safety
/// Every output is valid for a write; a nonnull `grad` is valid for `M * N` values.
unsafe fn write_all<T: Float, const N: usize, const M: usize>(
    outs: [*mut RmMeasuredOut<T>; M],
    grad: *mut T,
    staged: &Staged<T, N, M>,
) {
    for (pointer, out) in outs.into_iter().zip(&staged.outs) {
        // SAFETY: the caller checked the pointer; the output is separate storage.
        unsafe { super::uncertain::stage_out(pointer, out.value, out.std_dev, out.note) };
    }
    if !grad.is_null() {
        // SAFETY: the caller guarantees `M * N` writable values.
        let target = unsafe { core::slice::from_raw_parts_mut(grad, M * N) };
        for (d, g) in target.iter_mut().zip(staged.grad.iter().flatten()) {
            *d = *g;
        }
    }
}

/// Reads `N` values.
///
/// # Safety
/// `p` is valid for `N` reads.
unsafe fn read_n<T: Float, const N: usize>(p: *const T) -> [T; N] {
    // SAFETY: the caller guarantees `N` readable values.
    let source = unsafe { core::slice::from_raw_parts(p, N) };
    let mut out = [T::ZERO; N];
    for (d, s) in out.iter_mut().zip(source) {
        *d = *s;
    }
    out
}

/// Reads a row-major correlation matrix, or `None` for null (identity).
///
/// # Safety
/// A nonnull `p` is valid for `N * N` reads.
unsafe fn read_corr<const N: usize>(p: *const f64) -> Option<[[f64; N]; N]> {
    if p.is_null() {
        return None;
    }
    // SAFETY: the caller guarantees `N * N` readable values.
    let source = unsafe { core::slice::from_raw_parts(p, N * N) };
    let mut out = [[0.0; N]; N];
    for (d, s) in out.iter_mut().flatten().zip(source) {
        *d = *s;
    }
    Some(out)
}

fn check_all<T: Float>(sd: &[T]) -> Result<(), Fault> {
    if sd.iter().all(|s| s.is_finite() && *s >= T::ZERO) {
        Ok(())
    } else {
        Err(std_dev_fault(1))
    }
}

/// Writes the detail once: the failure, or code 0 naming an unavailable output.
fn finish_note(result: Result<(), Fault>, why: Why, detail: *mut RmExtremeErrorDetail) -> i32 {
    match (result, why) {
        (Ok(()), Some((field, reason))) => {
            let mut value = EMPTY_DETAIL;
            copy_text(&mut value.field, field);
            copy_text(&mut value.reason, reason);
            if !detail.is_null() {
                // SAFETY: the export caller guarantees aligned writable storage.
                unsafe { detail.write(value) };
            }
            0
        }
        (result, _) => finish(result, detail),
    }
}

macro_rules! measured_u {
    ($f:ident, $t:ty, $core:ident, $conv:ident, $n:literal, [$($arg:ident),+], [$($out:ident => $label:literal),+]) => {
        #[doc = concat!("The measured call of `", stringify!($core), "`: plain input order, one measured output per field, detail last.")]
        ///
        /// # Safety
        /// Each nonnull output is aligned, writable and separate. `detail` is null, or aligned and
        /// writable for one struct. Nothing is written when the call fails.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: RmMeasured<$t>,)+ $($out: *mut RmMeasuredOut<$t>,)+ detail: *mut RmExtremeErrorDetail) -> i32 {
            let params = [$(stringify!($arg),)+ $(stringify!($out)),+];
            let mut why = None;
            let result = run(&params, || {
                $(not_null(stringify!($out), $out)?;)+
                for (i, m) in [$($arg),+].iter().enumerate() {
                    check_std_dev(m, i32::try_from(i).unwrap_or(0))?;
                }
                let fields = $conv::<$t, $n>(ricemath_extreme::$core($(measured($arg, &params)?),+), &params)?;
                let staged = stage(fields, &params, [$($label),+])?;
                why = staged.why;
                // SAFETY: every output pointer was checked and the caller guarantees separate storage.
                unsafe { write_all([$($out),+], core::ptr::null_mut(), &staged) };
                Ok(())
            });
            finish_note(result, why, detail)
        }
    };
}

macro_rules! measured_p {
    ($f:ident, $t:ty, $core:ident, $conv:ident, $n:literal, [$($arg:ident),+], [$($out:ident => $label:literal),+]) => {
        #[doc = concat!("The `_propagate` call of `", stringify!($core), "`: arrays in plain order, a row-major correlation or null, row-major `out_grad` or null.")]
        ///
        /// # Safety
        /// `value` and `std_dev` are valid for the input count; `correlation` is null or valid for its
        /// square; each nonnull output is aligned, writable and separate; `out_grad` is null or valid
        /// for outputs times inputs values; `detail` is null or valid for one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(value: *const $t, std_dev: *const $t, correlation: *const f64, $($out: *mut RmMeasuredOut<$t>,)+ out_grad: *mut $t, detail: *mut RmExtremeErrorDetail) -> i32 {
            let params = ["value", "std_dev", "correlation", $(stringify!($out),)+ "out_grad"];
            let mut why = None;
            let result = run(&params, || {
                not_null("value", value.cast_mut())?;
                not_null("std_dev", std_dev.cast_mut())?;
                $(not_null(stringify!($out), $out)?;)+
                // SAFETY: both pointers were checked and the caller guarantees the input count.
                let v = unsafe { read_n::<$t, $n>(value) };
                // SAFETY: as above.
                let s = unsafe { read_n::<$t, $n>(std_dev) };
                check_all(&s)?;
                // SAFETY: the caller guarantees the square when the pointer is nonnull.
                let corr = unsafe { read_corr::<$n>(correlation) };
                let fields = $conv::<$t, $n>(ricemath_extreme::$core(v, s, corr.as_ref()), &params)?;
                // The input names let a near_limit note carry the input position.
                let names = [$(stringify!($arg)),+];
                let staged = stage(fields, &names, [$($label),+])?;
                why = staged.why;
                // SAFETY: every output pointer was checked and the caller guarantees separate storage.
                unsafe { write_all([$($out),+], out_grad, &staged) };
                Ok(())
            });
            finish_note(result, why, detail)
        }
    };
}

macro_rules! one_fn {
    ($u:ident, $u32:ident, $p:ident, $p32:ident, $cu:ident, $cp:ident, $n:literal, [$($arg:ident),+]) => {
        measured_u! { $u, f64, $cu, conv_one_u, $n, [$($arg),+], [out => "out"] }
        measured_u! { $u32, f32, $cu, conv_one_u, $n, [$($arg),+], [out => "out"] }
        measured_p! { $p, f64, $cp, conv_one_p, $n, [$($arg),+], [out => "out"] }
        measured_p! { $p32, f32, $cp, conv_one_p, $n, [$($arg),+], [out => "out"] }
    };
}
macro_rules! lm_fn {
    ($u:ident, $u32:ident, $p:ident, $p32:ident, $cu:ident, $cp:ident) => {
        measured_u! { $u, f64, $cu, conv_lm_u, 3, [loc, scale, shape], [out_l1 => "l1", out_l2 => "l2", out_l3 => "l3"] }
        measured_u! { $u32, f32, $cu, conv_lm_u, 3, [loc, scale, shape], [out_l1 => "l1", out_l2 => "l2", out_l3 => "l3"] }
        measured_p! { $p, f64, $cp, conv_many_p, 3, [loc, scale, shape], [out_l1 => "l1", out_l2 => "l2", out_l3 => "l3"] }
        measured_p! { $p32, f32, $cp, conv_many_p, 3, [loc, scale, shape], [out_l1 => "l1", out_l2 => "l2", out_l3 => "l3"] }
    };
}
macro_rules! grad_fn {
    ($u:ident, $u32:ident, $p:ident, $p32:ident, $cu:ident, $cp:ident, $n:literal, [$($arg:ident),+], [$a:ident, $b:ident, $c:ident]) => {
        measured_u! { $u, f64, $cu, conv_grad_u, $n, [$($arg),+], [$a => "first", $b => "scale", $c => "shape"] }
        measured_u! { $u32, f32, $cu, conv_grad_u, $n, [$($arg),+], [$a => "first", $b => "scale", $c => "shape"] }
        measured_p! { $p, f64, $cp, conv_many_p, $n, [$($arg),+], [$a => "first", $b => "scale", $c => "shape"] }
        measured_p! { $p32, f32, $cp, conv_many_p, $n, [$($arg),+], [$a => "first", $b => "scale", $c => "shape"] }
    };
}

include!("uncertain_invocations.rs");
