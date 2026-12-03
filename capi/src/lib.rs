//! Stateless C boundary for extreme value distributions and moments.
//! The reason and core field name cross the boundary in the caller-owned error detail struct.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_extreme::{Error, Float, LMoments, Params, gev, gpd, lmoments, moments};
use ricemath_extreme::{gev_mle, gpd_mle, likelihood, pwm_fit, return_level, sample, threshold};
// The core functions return errors and do not panic; a static library is the last Rust artifact of a firmware image, so it must hold the handler; firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_EXTREME_OK: i32 = 0;
/// Invalid input (`Error::InvalidInput`).
pub const RM_EXTREME_INVALID_INPUT: i32 = 1;
/// No finite value (`Error::NoValue`).
pub const RM_EXTREME_NO_VALUE: i32 = 2;
/// Iteration did not converge (`Error::NoConvergence`).
pub const RM_EXTREME_NO_CONVERGENCE: i32 = 3;
/// Null caller pointer.
pub const RM_EXTREME_NULL_POINTER: i32 = 4;
/// Caught Rust panic.
pub const RM_EXTREME_PANIC: i32 = 5;
/// Core error variant unknown to this version.
pub const RM_EXTREME_UNKNOWN_ERROR: i32 = 6;
/// Validity bit for `RmExtremeErrorDetail::expected`.
pub const RM_EXTREME_DETAIL_EXPECTED: u32 = 1;
/// Validity bit for `RmExtremeErrorDetail::found`.
pub const RM_EXTREME_DETAIL_FOUND: u32 = 2;
/// Validity bit for `RmExtremeErrorDetail::index`.
pub const RM_EXTREME_DETAIL_INDEX: u32 = 4;
/// Validity bit for `RmExtremeErrorDetail::expected_value`.
pub const RM_EXTREME_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Validity bit for `RmExtremeErrorDetail::found_value`.
pub const RM_EXTREME_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error details shared by both precisions; unset numbers are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmExtremeErrorDetail {
    /// Full result code, including the C argument position.
    pub code: i32,
    /// Bits identifying valid numeric fields; currently always zero.
    pub set: u32,
    /// Expected count, valid only with `RM_EXTREME_DETAIL_EXPECTED`.
    pub expected: u64,
    /// Observed count, valid only with `RM_EXTREME_DETAIL_FOUND`.
    pub found: u64,
    /// Observed index, valid only with `RM_EXTREME_DETAIL_INDEX`.
    pub index: u64,
    /// Expected value, valid only with `RM_EXTREME_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// Observed value, valid only with `RM_EXTREME_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// Core field name as NUL-terminated UTF-8, at most 31 bytes.
    pub field: [c_char; 32],
    /// Reason as NUL-terminated UTF-8, at most 127 bytes.
    pub reason: [c_char; 128],
}
const EMPTY_DETAIL: RmExtremeErrorDetail = RmExtremeErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
/// Compact error held until the boundary writes the caller's details.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
impl Fault {
    /// Builds zero-padded details with texts truncated at UTF-8 character boundaries.
    #[must_use]
    pub fn detail(&self) -> RmExtremeErrorDetail {
        let mut detail = EMPTY_DETAIL;
        detail.code = self.code;
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}
fn copy_text(output: &mut [c_char], text: &str) {
    let mut end = text.len().min(output.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (dst, byte) in output.iter_mut().zip(text.bytes().take(end)) {
        *dst = c_char::from_ne_bytes([byte]);
    }
}
/// Retains a core error's name and reason with its C result code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
/// C layout of the core Params output.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmExtremeParams<T> {
    /// Location in data units.
    pub loc: T,
    /// Scale in data units.
    pub scale: T,
    /// Unitless shape.
    pub shape: T,
}
/// C layout of the core `LMoments` output.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmExtremeLMoments<T> {
    /// Mean in data units.
    pub l1: T,
    /// L-scale in data units.
    pub l2: T,
    /// Third L-moment in data units.
    pub l3: T,
    /// Unitless L-skewness.
    pub t3: T,
}
/// Copies core parameters to the C output layout.
#[must_use]
pub fn params_of<T: Float>(p: &Params<T>) -> RmExtremeParams<T> {
    let &Params { loc, scale, shape } = p;
    RmExtremeParams { loc, scale, shape }
}
/// Copies core L-moments to the C output layout.
#[must_use]
pub fn l_moments_of<T: Float>(m: &LMoments<T>) -> RmExtremeLMoments<T> {
    let &LMoments { l1, l2, l3, t3 } = m;
    RmExtremeLMoments { l1, l2, l3, t3 }
}
fn code(kind: i32, name: &str, params: &[&str]) -> i32 {
    (1..)
        .zip(params)
        .find(|(_, p)| **p == name)
        .map_or(kind, |(position, _)| kind + 256 * position)
}
/// Encodes an error kind and its first matching C parameter position.
#[must_use]
pub fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => code(RM_EXTREME_INVALID_INPUT, name, params),
        Error::NoValue { .. } => RM_EXTREME_NO_VALUE,
        Error::NoConvergence { .. } => RM_EXTREME_NO_CONVERGENCE,
        _ => RM_EXTREME_UNKNOWN_ERROR,
    }
}
enum Fail {
    Null(&'static str),
    Core(Error),
}
impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
fn not_null<T>(name: &'static str, pointer: *mut T) -> Result<(), Fail> {
    (!pointer.is_null()).then_some(()).ok_or(Fail::Null(name))
}
fn run(params: &[&str], body: impl FnOnce() -> Result<(), Fail>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(body)) else {
        return Err(Fault {
            code: RM_EXTREME_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = body();
    result.map_err(|fail| match fail {
        Fail::Null(name) => Fault {
            code: code(RM_EXTREME_NULL_POINTER, name, params),
            field: name,
            reason: "the pointer is null",
        },
        Fail::Core(e) => fault_of(&e, params),
    })
}
fn finish(result: Result<(), Fault>, detail: *mut RmExtremeErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| EMPTY_DETAIL);
    if !detail.is_null() {
        // SAFETY: the export caller guarantees aligned writable, nonoverlapping storage.
        unsafe {
            detail.write(value);
        }
    }
    value.code
}
macro_rules! numbers {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        numbers! { @one $doc, $f, f64, f64, |v: &f64| *v, $module::$core, $($arg),+ }
        numbers! { @one $doc, $f32, f32, f32, |v: &f32| *v, $module::$core, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $output:ty, $convert:expr, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// A nonnull `out` must be aligned, writable and exclusively accessible for one output value.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument. The library does not check overlap.
        /// Each call in progress uses its own struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $t,)+ out: *mut $output, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(run(&[$(stringify!($arg),)+ "out"], || {
                not_null("out", out)?;
                let value = $module::$core($($arg),+)?;
                // SAFETY: null was rejected; the caller guarantees aligned, exclusive writable storage.
                unsafe { out.write(($convert)(&value)); }
                Ok(())
            }), detail)
        }
    };
}
macro_rules! l_moments {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        numbers! { @one $doc, $f, f64, RmExtremeLMoments<f64>, l_moments_of, $module::$core, $($arg),+ }
        numbers! { @one $doc, $f32, f32, RmExtremeLMoments<f32>, l_moments_of, $module::$core, $($arg),+ }
    };
}

unsafe fn sample_slice<'a, T>(
    name: &'static str,
    pointer: *const T,
    len: usize,
) -> Result<&'a [T], Fail> {
    not_null(name, pointer.cast_mut())?;
    // SAFETY: the caller guarantees aligned readable storage for len values, including an empty slice.
    Ok(unsafe { core::slice::from_raw_parts(pointer, len) })
}
macro_rules! data_number {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*) => {
        data_number! { @one $doc, $f, f64, f64, |v: &f64| *v, $module::$core $(, $arg)* }
        data_number! { @one $doc, $f32, f32, f32, |v: &f32| *v, $module::$core $(, $arg)* }
    };
    (@one $doc:literal, $f:ident, $t:ty, $output:ty, $convert:expr, $module:ident::$core:ident $(, $arg:ident)*) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull `data` must be aligned and valid for `data_len` reads through the call.
        /// Nonnull `out` must be aligned, writable and exclusively accessible for one output.
        /// `detail` is null or aligned and writable for one struct; it does not overlap another argument.
        /// Input and output storage must not overlap. Each call uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(data: *const $t, data_len: usize, $($arg: $t,)* out: *mut $output, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(run(&["data", "data_len", $(stringify!($arg),)* "out"], || {
                not_null("data", data.cast_mut())?;
                not_null("out", out)?;
                // SAFETY: null was rejected and the caller guarantees data_len readable elements.
                let data = unsafe { sample_slice("data", data, data_len) }?;
                let value = $module::$core(data $(, $arg)*)?;
                // SAFETY: null was rejected and the caller guarantees separate writable storage.
                unsafe { out.write(($convert)(&value)); }
                Ok(())
            }), detail)
        }
    };
}
macro_rules! data_params {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*) => {
        data_number! { @one $doc, $f, f64, RmExtremeParams<f64>, params_of, $module::$core $(, $arg)* }
        data_number! { @one $doc, $f32, f32, RmExtremeParams<f32>, params_of, $module::$core $(, $arg)* }
    };
}
macro_rules! data_l_moments {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*) => {
        data_number! { @one $doc, $f, f64, RmExtremeLMoments<f64>, l_moments_of, $module::$core $(, $arg)* }
        data_number! { @one $doc, $f32, f32, RmExtremeLMoments<f32>, l_moments_of, $module::$core $(, $arg)* }
    };
}
/// Writes the values of a fixed-size result to consecutive outputs, matrices row by row.
trait Values<T> {
    /// Writes every value from `out` onward.
    ///
    /// # Safety
    /// `out` must be aligned and writable for every value.
    unsafe fn put(&self, out: *mut T);
}
impl<T: Copy, const N: usize> Values<T> for [T; N] {
    unsafe fn put(&self, out: *mut T) {
        for (i, value) in self.iter().enumerate() {
            // SAFETY: the caller guarantees writable storage for N values.
            let slot = unsafe { out.add(i) };
            // SAFETY: `slot` is one of those N writable values.
            unsafe { slot.write(*value) };
        }
    }
}
impl<T: Copy, const N: usize, const M: usize> Values<T> for [[T; N]; M] {
    unsafe fn put(&self, out: *mut T) {
        for (i, row) in self.iter().enumerate() {
            // SAFETY: the caller guarantees writable storage for N * M values.
            let start = unsafe { out.add(i * N) };
            // SAFETY: `start` begins a row of N writable values.
            unsafe { row.put(start) };
        }
    }
}
macro_rules! data_count {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*) => {
        data_count! { @one $doc, $f, f64, f64, $module::$core $(, $arg)* }
        data_count! { @one $doc, $f32, f32, f32, $module::$core $(, $arg)* }
    };
    (@one $doc:literal, $f:ident, $t:ty, $output:ty, $module:ident::$core:ident $(, $arg:ident)*) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull `data` must be aligned and valid for `data_len` reads through the call.
        /// Nonnull `out` must be aligned, writable and exclusively accessible for one output.
        /// `detail` is null or aligned and writable for one struct; it does not overlap another argument.
        /// Input and output storage must not overlap. Each call uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(data: *const $t, data_len: usize, r: usize, $($arg: $t,)* out: *mut $output, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(run(&["data", "data_len", "r", $(stringify!($arg),)* "out"], || {
                not_null("data", data.cast_mut())?;
                not_null("out", out)?;
                // SAFETY: null was rejected and the caller guarantees data_len readable elements.
                let data = unsafe { sample_slice("data", data, data_len) }?;
                let value = $module::$core(data, r $(, $arg)*)?;
                // SAFETY: null was rejected and the caller guarantees separate writable storage.
                unsafe { out.write(value); }
                Ok(())
            }), detail)
        }
    };
}
macro_rules! data_array {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*) => {
        data_array! { @one $doc, $f, f64, $module::$core $(, $arg)* }
        data_array! { @one $doc, $f32, f32, $module::$core $(, $arg)* }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident $(, $arg:ident)*) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull `data` must be aligned and valid for `data_len` reads through the call.
        /// Nonnull `out` must be aligned, writable and exclusively accessible for every output value.
        /// `detail` is null or aligned and writable for one struct; it does not overlap another argument.
        /// Input and output storage must not overlap. Each call uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(data: *const $t, data_len: usize, $($arg: $t,)* out: *mut $t, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(run(&["data", "data_len", $(stringify!($arg),)* "out"], || {
                not_null("data", data.cast_mut())?;
                not_null("out", out)?;
                // SAFETY: null was rejected and the caller guarantees data_len readable elements.
                let data = unsafe { sample_slice("data", data, data_len) }?;
                let value = $module::$core(data $(, $arg)*)?;
                // SAFETY: null was rejected and the caller guarantees writable storage for every value.
                unsafe { value.put(out); }
                Ok(())
            }), detail)
        }
    };
}
macro_rules! gradient {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+; $($out:ident),+) => {
        gradient! { @one $doc, $f, f64, $module::$core, $($arg),+; $($out),+ }
        gradient! { @one $doc, $f32, f32, $module::$core, $($arg),+; $($out),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+; $($out:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each nonnull output must be aligned, writable and exclusively accessible for one value.
        /// `detail` is null or aligned and writable for one struct. All outputs and detail must be separate.
        /// Each call uses its own detail struct; the library does not check overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $t,)+ $($out: *mut $t,)+ detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(run(&[$(stringify!($arg),)+ $(stringify!($out)),+], || {
                $(not_null(stringify!($out), $out)?;)+
                let values = $module::$core($($arg),+)?;
                for (pointer, value) in [$($out),+].into_iter().zip(values) {
                    // SAFETY: every pointer was checked and the caller guarantees separate writable storage.
                    unsafe { pointer.write(value); }
                }
                Ok(())
            }), detail)
        }
    };
}

macro_rules! variance {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        variance! { @one $doc, $f, f64, $module::$core, $($arg),+ }
        variance! { @one $doc, $f32, f32, $module::$core, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull `cov` must be aligned and valid for 9 reads in row order through the call.
        /// Nonnull `out` must be aligned, writable and exclusively accessible for one value.
        /// `detail` is null or aligned and writable for one struct. Storage must not overlap.
        /// Each call uses its own detail struct; the library does not check overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $t,)+ cov: *const $t, out: *mut $t, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(run(&[$(stringify!($arg),)+ "cov", "out"], || {
                not_null("cov", cov.cast_mut())?;
                not_null("out", out)?;
                // SAFETY: null was rejected; a 3 by 3 array has scalar alignment and nine readable values.
                let cov = unsafe { cov.cast::<[[$t; 3]; 3]>().read() };
                let value = $module::$core($($arg,)+ &cov)?;
                // SAFETY: null was rejected and the caller guarantees separate writable storage.
                unsafe { out.write(value); }
                Ok(())
            }), detail)
        }
    };
}
macro_rules! data_tail {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*) => {
        data_tail! { @one $doc, $f, f64, f64, $module::$core $(, $arg)* }
        data_tail! { @one $doc, $f32, f32, f32, $module::$core $(, $arg)* }
    };
    (@one $doc:literal, $f:ident, $t:ty, $output:ty, $module:ident::$core:ident $(, $arg:ident)*) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull `data` must be aligned and valid for `data_len` reads through the call.
        /// Nonnull `out` must be aligned, writable and exclusively accessible for one output.
        /// `detail` is null or aligned and writable for one struct; it does not overlap another argument.
        /// Input and output storage must not overlap. Each call uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(data: *const $t, data_len: usize, k: usize, $($arg: $t,)* out: *mut $output, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(run(&["data", "data_len", "k", $(stringify!($arg),)* "out"], || {
                not_null("data", data.cast_mut())?;
                not_null("out", out)?;
                // SAFETY: null was rejected and the caller guarantees data_len readable elements.
                let data = unsafe { sample_slice("data", data, data_len) }?;
                let value = $module::$core(data, k $(, $arg)*)?;
                // SAFETY: null was rejected and the caller guarantees separate writable storage.
                unsafe { out.write(value); }
                Ok(())
            }), detail)
        }
    };
}
macro_rules! data_index {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*; $index:ident) => {
        data_index! { @one $doc, $f, f64, f64, $module::$core $(, $arg)*; $index }
        data_index! { @one $doc, $f32, f32, f32, $module::$core $(, $arg)*; $index }
    };
    (@one $doc:literal, $f:ident, $t:ty, $output:ty, $module:ident::$core:ident $(, $arg:ident)*; $index:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull `data` must be aligned and valid for `data_len` reads through the call.
        /// Nonnull `out` must be aligned, writable and exclusively accessible for one output.
        /// `detail` is null or aligned and writable for one struct; it does not overlap another argument.
        /// Input and output storage must not overlap. Each call uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(data: *const $t, data_len: usize, $($arg: $t,)* $index: usize, out: *mut $output, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(run(&["data", "data_len", $(stringify!($arg),)* stringify!($index), "out"], || {
                not_null("data", data.cast_mut())?;
                not_null("out", out)?;
                // SAFETY: null was rejected and the caller guarantees data_len readable elements.
                let data = unsafe { sample_slice("data", data, data_len) }?;
                let value = $module::$core(data $(, $arg)*, $index)?;
                // SAFETY: null was rejected and the caller guarantees separate writable storage.
                unsafe { out.write(value); }
                Ok(())
            }), detail)
        }
    };
}
macro_rules! data_run {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*) => {
        data_run! { @one $doc, $f, f64, f64, |v: &f64| *v, $module::$core $(, $arg)* }
        data_run! { @one $doc, $f32, f32, f32, |v: &f32| *v, $module::$core $(, $arg)* }
    };
    (@one $doc:literal, $f:ident, $t:ty, $output:ty, $convert:expr, $module:ident::$core:ident $(, $arg:ident)*) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull `data` must be aligned and valid for `data_len` reads through the call.
        /// Nonnull `out` must be aligned, writable and exclusively accessible for one output.
        /// `detail` is null or aligned and writable for one struct; it does not overlap another argument.
        /// Input and output storage must not overlap. Each call uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(data: *const $t, data_len: usize, $($arg: $t,)* run: usize, out: *mut $output, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(crate::run(&["data", "data_len", $(stringify!($arg),)* "run", "out"], || {
                not_null("data", data.cast_mut())?;
                not_null("out", out)?;
                // SAFETY: null was rejected and the caller guarantees data_len readable elements.
                let data = unsafe { sample_slice("data", data, data_len) }?;
                let value = $module::$core(data $(, $arg)*, run)?;
                // SAFETY: null was rejected and the caller guarantees separate writable storage.
                unsafe { out.write(($convert)(&value)); }
                Ok(())
            }), detail)
        }
    };
}
macro_rules! data_clusters {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*) => {
        data_clusters! { @one $doc, $f, f64, usize, |v: &usize| *v, $module::$core $(, $arg)* }
        data_clusters! { @one $doc, $f32, f32, usize, |v: &usize| *v, $module::$core $(, $arg)* }
    };
    (@one $doc:literal, $f:ident, $t:ty, $output:ty, $convert:expr, $module:ident::$core:ident $(, $arg:ident)*) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull `data` must be aligned and valid for `data_len` reads through the call.
        /// Nonnull `out` must be aligned, writable and exclusively accessible for one output.
        /// `detail` is null or aligned and writable for one struct; it does not overlap another argument.
        /// Input and output storage must not overlap. Each call uses its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(data: *const $t, data_len: usize, $($arg: $t,)* run: usize, out: *mut $output, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(crate::run(&["data", "data_len", $(stringify!($arg),)* "run", "out"], || {
                not_null("data", data.cast_mut())?;
                not_null("out", out)?;
                // SAFETY: null was rejected and the caller guarantees data_len readable elements.
                let data = unsafe { sample_slice("data", data, data_len) }?;
                let value = $module::$core(data $(, $arg)*, run)?;
                // SAFETY: null was rejected and the caller guarantees separate writable storage.
                unsafe { out.write(($convert)(&value)); }
                Ok(())
            }), detail)
        }
    };
}
macro_rules! data_index_count {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident $(, $arg:ident)*; $index:ident) => {
        data_index! { @one $doc, $f, f64, usize, $module::$core $(, $arg)*; $index }
        data_index! { @one $doc, $f32, f32, usize, $module::$core $(, $arg)*; $index }
    };
}
macro_rules! interval {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        interval! { @one $doc, $f, f64, $module::$core, $($arg),+ }
        interval! { @one $doc, $f32, f32, $module::$core, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Nonnull `cov` must be aligned and valid for 9 reads in row order through the call.
        /// Nonnull `out` must be aligned, writable and exclusively accessible for two values.
        /// `detail` is null or aligned and writable for one struct. Storage must not overlap.
        /// Each call uses its own detail struct; the library does not check overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $t,)+ cov: *const $t, z: $t, out: *mut $t, detail: *mut RmExtremeErrorDetail) -> i32 {
            finish(run(&[$(stringify!($arg),)+ "cov", "z", "out"], || {
                not_null("cov", cov.cast_mut())?;
                not_null("out", out)?;
                // SAFETY: null was rejected; a 3 by 3 array has scalar alignment and nine readable values.
                let cov = unsafe { cov.cast::<[[$t; 3]; 3]>().read() };
                let value = $module::$core($($arg,)+ &cov, z)?;
                // SAFETY: null was rejected and the caller guarantees separate writable storage.
                unsafe { value.put(out); }
                Ok(())
            }), detail)
        }
    };
}
data_l_moments! { "The sample L-moments in data units and unitless L-skewness.", rm_extreme_sample_l_moments, rm_extreme_sample_l_moments_f32, sample::sample_l_moments }
data_params! { "The PWM GEV fit with location and scale in data units and unitless shape.", rm_extreme_gev_fit_pwm, rm_extreme_gev_fit_pwm_f32, pwm_fit::gev_fit_pwm }
data_params! { "The PWM GPD fit with threshold and scale in data units and unitless shape.", rm_extreme_gpd_fit_pwm, rm_extreme_gpd_fit_pwm_f32, pwm_fit::gpd_fit_pwm, threshold }
data_params! { "The maximum likelihood GEV fit with location and scale in data units and unitless shape.", rm_extreme_gev_fit_mle, rm_extreme_gev_fit_mle_f32, gev_mle::gev_fit_mle }
data_params! { "The maximum likelihood GPD fit with threshold and scale in data units and unitless shape.", rm_extreme_gpd_fit_mle, rm_extreme_gpd_fit_mle_f32, gpd_mle::gpd_fit_mle, threshold }
data_number! { "The GEV sample log-likelihood in log inverse data units.", rm_extreme_gev_log_likelihood, rm_extreme_gev_log_likelihood_f32, likelihood::gev_log_likelihood, loc, scale, shape }
data_number! { "The GPD sample log-likelihood in log inverse data units.", rm_extreme_gpd_log_likelihood, rm_extreme_gpd_log_likelihood_f32, likelihood::gpd_log_likelihood, threshold, scale, shape }
data_number! { "The sample mean excess in data units.", rm_extreme_mean_excess, rm_extreme_mean_excess_f32, threshold::mean_excess, threshold }
numbers! { "The GEV return level in data units.", rm_extreme_gev_return_level, rm_extreme_gev_return_level_f32, return_level::gev_return_level, period, loc, scale, shape }
numbers! { "The GPD return level in data units.", rm_extreme_gpd_return_level, rm_extreme_gpd_return_level_f32, return_level::gpd_return_level, period, rate, threshold, scale, shape }
numbers! { "The GPD mean excess in data units.", rm_extreme_gpd_mean_excess, rm_extreme_gpd_mean_excess_f32, threshold::gpd_mean_excess, level, threshold, scale, shape }
gradient! { "The GEV return level gradient in unitless, unitless and data units, respectively.", rm_extreme_gev_return_level_gradient, rm_extreme_gev_return_level_gradient_f32, return_level::gev_return_level_gradient, period, loc, scale, shape; out_loc, out_scale, out_shape }
variance! { "The GEV return level variance in squared data units.", rm_extreme_gev_return_level_variance, rm_extreme_gev_return_level_variance_f32, return_level::gev_return_level_variance, period, loc, scale, shape }
gradient! { "The GPD return level gradient in data units, unitless and data units, respectively.", rm_extreme_gpd_return_level_gradient, rm_extreme_gpd_return_level_gradient_f32, return_level::gpd_return_level_gradient, period, rate, threshold, scale, shape; out_rate, out_scale, out_shape }
variance! { "The GPD return level variance in squared data units.", rm_extreme_gpd_return_level_variance, rm_extreme_gpd_return_level_variance_f32, return_level::gpd_return_level_variance, period, rate, threshold, scale, shape }
numbers! { "The GEV pdf in inverse data units.", rm_extreme_gev_pdf, rm_extreme_gev_pdf_f32, gev::gev_pdf, x, loc, scale, shape }
numbers! { "The GEV log density in log inverse data units.", rm_extreme_gev_ln_pdf, rm_extreme_gev_ln_pdf_f32, gev::gev_ln_pdf, x, loc, scale, shape }
numbers! { "The GEV cdf in unitless probability.", rm_extreme_gev_cdf, rm_extreme_gev_cdf_f32, gev::gev_cdf, x, loc, scale, shape }
numbers! { "The GEV sf in unitless probability.", rm_extreme_gev_sf, rm_extreme_gev_sf_f32, gev::gev_sf, x, loc, scale, shape }
numbers! { "The GEV quantile in data units.", rm_extreme_gev_quantile, rm_extreme_gev_quantile_f32, gev::gev_quantile, p, loc, scale, shape }
numbers! { "The GPD pdf in inverse data units.", rm_extreme_gpd_pdf, rm_extreme_gpd_pdf_f32, gpd::gpd_pdf, x, loc, scale, shape }
numbers! { "The GPD log density in log inverse data units.", rm_extreme_gpd_ln_pdf, rm_extreme_gpd_ln_pdf_f32, gpd::gpd_ln_pdf, x, loc, scale, shape }
numbers! { "The GPD cdf in unitless probability.", rm_extreme_gpd_cdf, rm_extreme_gpd_cdf_f32, gpd::gpd_cdf, x, loc, scale, shape }
numbers! { "The GPD sf in unitless probability.", rm_extreme_gpd_sf, rm_extreme_gpd_sf_f32, gpd::gpd_sf, x, loc, scale, shape }
numbers! { "The GPD quantile in data units.", rm_extreme_gpd_quantile, rm_extreme_gpd_quantile_f32, gpd::gpd_quantile, p, loc, scale, shape }
numbers! { "The GEV mean in data units.", rm_extreme_gev_mean, rm_extreme_gev_mean_f32, moments::gev_mean, loc, scale, shape }
numbers! { "The GEV variance in squared data units.", rm_extreme_gev_variance, rm_extreme_gev_variance_f32, moments::gev_variance, loc, scale, shape }
numbers! { "The GPD mean in data units.", rm_extreme_gpd_mean, rm_extreme_gpd_mean_f32, moments::gpd_mean, loc, scale, shape }
numbers! { "The GPD variance in squared data units.", rm_extreme_gpd_variance, rm_extreme_gpd_variance_f32, moments::gpd_variance, loc, scale, shape }
l_moments! { "The GEV L-moments in data units and unitless L-skewness.", rm_extreme_gev_l_moments, rm_extreme_gev_l_moments_f32, lmoments::gev_l_moments, loc, scale, shape }
l_moments! { "The GPD L-moments in data units and unitless L-skewness.", rm_extreme_gpd_l_moments, rm_extreme_gpd_l_moments_f32, lmoments::gpd_l_moments, loc, scale, shape }
data_count! { "The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.", rm_extreme_gev_r_largest_log_likelihood, rm_extreme_gev_r_largest_log_likelihood_f32, likelihood::gev_r_largest_log_likelihood, loc, scale, shape }
data_number! { "The point process log-likelihood of exceedances in log inverse data units.", rm_extreme_point_process_log_likelihood, rm_extreme_point_process_log_likelihood_f32, likelihood::point_process_log_likelihood, threshold, blocks, loc, scale, shape }
data_array! { "The GEV score, 3 values in loc, scale, shape order.", rm_extreme_gev_score, rm_extreme_gev_score_f32, likelihood::gev_score, loc, scale, shape }
data_array! { "The GEV observed information, 9 values row by row in loc, scale, shape order.", rm_extreme_gev_observed_information, rm_extreme_gev_observed_information_f32, likelihood::gev_observed_information, loc, scale, shape }
data_array! { "The GPD score, 2 values in scale, shape order.", rm_extreme_gpd_score, rm_extreme_gpd_score_f32, likelihood::gpd_score, threshold, scale, shape }
data_array! { "The GPD observed information, 4 values row by row in scale, shape order.", rm_extreme_gpd_observed_information, rm_extreme_gpd_observed_information_f32, likelihood::gpd_observed_information, threshold, scale, shape }
data_array! { "The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.", rm_extreme_gpd_profile_log_likelihood, rm_extreme_gpd_profile_log_likelihood_f32, gpd_mle::gpd_profile_log_likelihood, threshold, shape }
data_array! { "The GPD shape profile interval, 2 values: lower and upper shape.", rm_extreme_gpd_shape_profile_interval, rm_extreme_gpd_shape_profile_interval_f32, gpd_mle::gpd_shape_profile_interval, threshold, critical }
numbers! { "The GEV unitless L-kurtosis.", rm_extreme_gev_l_kurtosis, rm_extreme_gev_l_kurtosis_f32, lmoments::gev_l_kurtosis, shape }
numbers! { "The GEV unitless return period.", rm_extreme_gev_return_period, rm_extreme_gev_return_period_f32, return_level::gev_return_period, level, loc, scale, shape }
interval! { "The GEV return-level interval in data units.", rm_extreme_gev_return_level_interval, rm_extreme_gev_return_level_interval_f32, return_level::gev_return_level_interval, period, loc, scale, shape }
numbers! { "The GPD unitless L-kurtosis.", rm_extreme_gpd_l_kurtosis, rm_extreme_gpd_l_kurtosis_f32, lmoments::gpd_l_kurtosis, shape }
numbers! { "The GPD unitless return period.", rm_extreme_gpd_return_period, rm_extreme_gpd_return_period_f32, return_level::gpd_return_period, level, rate, threshold, scale, shape }
interval! { "The GPD return-level interval in data units.", rm_extreme_gpd_return_level_interval, rm_extreme_gpd_return_level_interval_f32, return_level::gpd_return_level_interval, period, rate, threshold, scale, shape }
data_tail! { "The hill estimator in unitless units.", rm_extreme_hill_estimator, rm_extreme_hill_estimator_f32, threshold::hill_estimator }
data_tail! { "The moment estimator in unitless units.", rm_extreme_moment_estimator, rm_extreme_moment_estimator_f32, threshold::moment_estimator }
data_tail! { "The pickands estimator in unitless units.", rm_extreme_pickands_estimator, rm_extreme_pickands_estimator_f32, threshold::pickands_estimator }
data_number! { "The unitless intervals extremal index.", rm_extreme_intervals_extremal_index, rm_extreme_intervals_extremal_index_f32, threshold::intervals_extremal_index, threshold }
data_clusters! { "The runs cluster count.", rm_extreme_runs_cluster_count, rm_extreme_runs_cluster_count_f32, threshold::runs_cluster_count, threshold }
data_run! { "The unitless runs extremal index.", rm_extreme_runs_extremal_index, rm_extreme_runs_extremal_index_f32, threshold::runs_extremal_index, threshold }
/// Extracts the kind from a full result code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static NUL-terminated name for the kind of a full result code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_error_kind_name(code: i32) -> *const c_char {
    match rm_extreme_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"no_convergence",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the core version as a static NUL-terminated string.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_version() -> *const c_char {
    static VERSION: [u8; ricemath_extreme::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_extreme::VERSION.len() + 1];
        let mut input = ricemath_extreme::VERSION.as_bytes();
        let mut output: &mut [u8] = &mut bytes;
        while let (Some((src, rest)), Some((dst, tail))) =
            (input.split_first(), output.split_first_mut())
        {
            *dst = *src;
            input = rest;
            output = tail;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
numbers! { "The gev l kurtosis result.", rm_extreme_gev_l_kurtosis, rm_extreme_gev_l_kurtosis_f32, lmoments::gev_l_kurtosis, shape }
numbers! { "The gpd l kurtosis result.", rm_extreme_gpd_l_kurtosis, rm_extreme_gpd_l_kurtosis_f32, lmoments::gpd_l_kurtosis, shape }
numbers! { "The gev return period result.", rm_extreme_gev_return_period, rm_extreme_gev_return_period_f32, return_level::gev_return_period, level, loc, scale, shape }
numbers! { "The gpd return period result.", rm_extreme_gpd_return_period, rm_extreme_gpd_return_period_f32, return_level::gpd_return_period, level, rate, threshold, scale, shape }
interval! { "The gev return level interval result.", rm_extreme_gev_return_level_interval, rm_extreme_gev_return_level_interval_f32, return_level::gev_return_level_interval, period, loc, scale, shape }
interval! { "The gpd return level interval result.", rm_extreme_gpd_return_level_interval, rm_extreme_gpd_return_level_interval_f32, return_level::gpd_return_level_interval, period, rate, threshold, scale, shape }
data_index_count! { "The runs cluster count result.", rm_extreme_runs_cluster_count, rm_extreme_runs_cluster_count_f32, threshold::runs_cluster_count, threshold; run }
data_index! { "The runs extremal index result.", rm_extreme_runs_extremal_index, rm_extreme_runs_extremal_index_f32, threshold::runs_extremal_index, threshold; run }
data_number! { "The intervals extremal index result.", rm_extreme_intervals_extremal_index, rm_extreme_intervals_extremal_index_f32, threshold::intervals_extremal_index, threshold }
data_index! { "The hill estimator result.", rm_extreme_hill_estimator, rm_extreme_hill_estimator_f32, threshold::hill_estimator; k }
data_index! { "The moment estimator result.", rm_extreme_moment_estimator, rm_extreme_moment_estimator_f32, threshold::moment_estimator; k }
data_index! { "The pickands estimator result.", rm_extreme_pickands_estimator, rm_extreme_pickands_estimator_f32, threshold::pickands_estimator; k }

#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! precision {
        ($f64:ident, $f32:ident, $($c64:ident, $c32:ident => $r:path, [$($v:expr),*];)*) => {
            precision! { @one $f64, f64, $($c64 => $r, [$($v),*];)* }
            precision! { @one $f32, f32, $($c32 => $r, [$($v),*];)* }
        };
        (@one $test:ident, $t:ty, $($c:ident => $r:path, [$($v:expr),*];)*) => {
            #[test]
            fn $test() {
                $(for shape in [-0.2, 0.0, 0.3] {
                    for value in [$($v),*] {
                        let mut out: $t = 123.0;
                        let expected = $r(value, 0.0, 1.0, shape);
                        // SAFETY: out is a live, aligned, exclusively borrowed scalar.
                        let status = unsafe { $c(value, 0.0, 1.0, shape, &raw mut out, core::ptr::null_mut()) };
                        let expected = match expected {
                            Ok(v) => (0, v.to_bits()),
                            Err(e) => (error_code(&e, &["x", "loc", "scale", "shape", "out"]), <$t>::to_bits(123.0)),
                        };
                        assert_eq!((status, out.to_bits()), expected);
                    }
                })*
            }
        };
    }
    precision! { scalar_f64, scalar_f32,
        rm_extreme_gev_pdf, rm_extreme_gev_pdf_f32 => gev::gev_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_ln_pdf, rm_extreme_gev_ln_pdf_f32 => gev::gev_ln_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_cdf, rm_extreme_gev_cdf_f32 => gev::gev_cdf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_sf, rm_extreme_gev_sf_f32 => gev::gev_sf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_quantile, rm_extreme_gev_quantile_f32 => gev::gev_quantile, [0.0, 0.25, 0.9];
        rm_extreme_gpd_pdf, rm_extreme_gpd_pdf_f32 => gpd::gpd_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_ln_pdf, rm_extreme_gpd_ln_pdf_f32 => gpd::gpd_ln_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_cdf, rm_extreme_gpd_cdf_f32 => gpd::gpd_cdf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_sf, rm_extreme_gpd_sf_f32 => gpd::gpd_sf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_quantile, rm_extreme_gpd_quantile_f32 => gpd::gpd_quantile, [0.0, 0.25, 0.9];
    }
    macro_rules! moments_test {
        ($test:ident, $t:ty, $mean:ident, $var:ident, $gm:ident, $gv:ident, $lm:ident, $gl:ident) => {
            #[test]
            fn $test() {
                for shape in [-0.2, 0.0, 0.3] {
                    let c: [unsafe extern "C" fn(
                        $t,
                        $t,
                        $t,
                        *mut $t,
                        *mut RmExtremeErrorDetail,
                    ) -> i32; 2] = [$mean, $var];
                    let r: [fn($t, $t, $t) -> Result<$t, Error>; 2] = [moments::$gm, moments::$gv];
                    for (c, r) in c.into_iter().zip(r) {
                        let mut out: $t = 123.0;
                        // SAFETY: out is live, aligned and writable.
                        let status = unsafe {
                            // SAFETY: out is live, aligned and writable; null detail is allowed.
                            c(0.0, 1.0, shape, &raw mut out, core::ptr::null_mut())
                        };
                        assert_eq!(status, 0);
                        assert_eq!(
                            Some(out.to_bits()),
                            r(0.0, 1.0, shape).ok().map(<$t>::to_bits)
                        );
                    }
                    let (l1, l2, l3, t3) = (123.0, 123.0, 123.0, 123.0);
                    let mut out = l_moments_of(&LMoments { l1, l2, l3, t3 });
                    // SAFETY: out is live, aligned and writable.
                    let status = unsafe {
                        // SAFETY: out is live, aligned and writable; null detail is allowed.
                        $lm(0.0, 1.0, shape, &raw mut out, core::ptr::null_mut())
                    };
                    assert_eq!(status, 0);
                    let expected = lmoments::$gl::<$t>(0.0, 1.0, shape).map(|m| l_moments_of(&m));
                    assert_eq!(
                        Some([out.l1, out.l2, out.l3, out.t3].map(<$t>::to_bits)),
                        expected
                            .ok()
                            .map(|m| [m.l1, m.l2, m.l3, m.t3].map(<$t>::to_bits))
                    );
                }
            }
        };
    }
    moments_test! { gev_moments_f64, f64, rm_extreme_gev_mean, rm_extreme_gev_variance, gev_mean, gev_variance, rm_extreme_gev_l_moments, gev_l_moments }
    moments_test! { gpd_moments_f64, f64, rm_extreme_gpd_mean, rm_extreme_gpd_variance, gpd_mean, gpd_variance, rm_extreme_gpd_l_moments, gpd_l_moments }
    moments_test! { gev_moments_f32, f32, rm_extreme_gev_mean_f32, rm_extreme_gev_variance_f32, gev_mean, gev_variance, rm_extreme_gev_l_moments_f32, gev_l_moments }
    moments_test! { gpd_moments_f32, f32, rm_extreme_gpd_mean_f32, rm_extreme_gpd_variance_f32, gpd_mean, gpd_variance, rm_extreme_gpd_l_moments_f32, gpd_l_moments }
    macro_rules! failure {
        ($fun:ident, $marker:expr, $want:expr, $($arg:expr),*) => {{
            let marker = $marker;
            let mut out = marker;
            // SAFETY: out is live, aligned and exclusively writable.
            let status = unsafe { $fun($($arg,)* &raw mut out, core::ptr::null_mut()) };
            assert_eq!(status, $want);
            assert_eq!(out, marker);
        }};
    }
    macro_rules! errors {
        ($invalid:ident, $absent:ident, $t:ty, $pdf:ident, $q:ident, $mean:ident, $var:ident, $ln:ident, $lm:ident, $glm:ident) => {
            #[test]
            fn $invalid() {
                for (x, loc, scale, shape, want) in [(<$t>::NAN, 0.0, 1.0, 0.0, 257), (0.0, <$t>::INFINITY, 1.0, 0.0, 513), (0.0, 0.0, 0.0, 0.0, 769), (0.0, 0.0, 1.0, <$t>::NAN, 1025)] {
                    failure! { $pdf, 123.0, want, x, loc, scale, shape };
                }
                failure! { $q, 123.0, 257, 1.5, 0.0, 1.0, 0.0 };
                for (loc, scale, shape, want) in [(<$t>::NAN, 1.0, 0.0, 257), (0.0, 0.0, 0.0, 513), (0.0, 1.0, <$t>::INFINITY, 769)] {
                    failure! { $mean, 123.0, want, loc, scale, shape };
                    failure! { $glm, l_moments_of(&LMoments { l1: 123.0, l2: 123.0, l3: 123.0, t3: 123.0 }), want, loc, scale, shape };
                }
            }
            #[test]
            fn $absent() {
                failure! { $q, 123.0, 2, 1.0, 0.0, 1.0, 0.1 };
                failure! { $ln, 123.0, 2, -20.0, 0.0, 1.0, 0.5 };
                failure! { $mean, 123.0, 2, 0.0, 1.0, 1.0 };
                failure! { $var, 123.0, 2, 0.0, 1.0, 0.5 };

                for scale in [0.0, 1.0] {
                    // SAFETY: null is supported and rejected before dereferencing.
                    let status = unsafe { $pdf(0.0, 0.0, scale, 0.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                    assert_eq!(status, 1284);
                }
                // SAFETY: null is supported and rejected before dereferencing.
                let status = unsafe { $mean(0.0, 1.0, 0.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                assert_eq!(status, 1028);
                // SAFETY: null is supported and rejected before dereferencing.
                let status = unsafe { $lm(0.0, 1.0, 0.0, core::ptr::null_mut(), core::ptr::null_mut()) };
                assert_eq!(status, 1028);
            }
        };
    }
    errors! { invalid_f64, absent_f64, f64, rm_extreme_gev_pdf, rm_extreme_gev_quantile, rm_extreme_gev_mean, rm_extreme_gev_variance, rm_extreme_gev_ln_pdf, rm_extreme_gev_l_moments, rm_extreme_gpd_l_moments }
    errors! { invalid_f32, absent_f32, f32, rm_extreme_gev_pdf_f32, rm_extreme_gev_quantile_f32, rm_extreme_gev_mean_f32, rm_extreme_gev_variance_f32, rm_extreme_gev_ln_pdf_f32, rm_extreme_gev_l_moments_f32, rm_extreme_gpd_l_moments_f32 }
    #[test]
    fn codes_and_text() {
        let unknown = Error::InvalidInput {
            name: "none",
            reason: "r",
        };
        assert_eq!(error_code(&unknown, &["x"]), 1);
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &["x"]), 3);
        assert_eq!(code(1, "x", &["x", "x"]), 257);
        assert_eq!(rm_extreme_error_kind(1284), 4);
        macro_rules! names {
            ($($c:expr => $text:expr),+) => { $(
                // SAFETY: each result is a static NUL-terminated string.
                let name = unsafe { core::ffi::CStr::from_ptr(rm_extreme_error_kind_name($c)) };
                assert_eq!(name, $text);
            )+ };
        }
        names! { 0 => c"ok", 1 => c"invalid_input", 2 => c"no_value", 3 => c"no_convergence", 4 => c"null_pointer", 5 => c"panic", 6 => c"unknown_error", 1284 => c"null_pointer", 99 => c"unknown" }
        // SAFETY: the version is a static NUL-terminated string.
        let version = unsafe { core::ffi::CStr::from_ptr(rm_extreme_version()) };
        assert_eq!(version.to_bytes(), ricemath_extreme::VERSION.as_bytes());
    }
    #[cfg(feature = "std")]
    #[test]
    fn catches_panic() {
        let mut d = dirty_detail();
        let status = finish(
            run(&[], || {
                assert_eq!(RM_EXTREME_OK, RM_EXTREME_PANIC);
                Ok(())
            }),
            &raw mut d,
        );
        assert_eq!(status, 5);
        check_detail(&d, 5, "", "the library had an internal error");
    }
    macro_rules! layout {
        ($t:ty, $size:expr, $($field:ident: $offset:expr),+) => {{
            assert_eq!(core::mem::size_of::<$t>(), $size);
            $(assert_eq!(core::mem::offset_of!($t, $field), $offset);)+
        }};
    }
    #[test]
    fn layouts_and_conversion() {
        layout! { RmExtremeParams<f64>, 24, loc: 0, scale: 8, shape: 16 };
        layout! { RmExtremeParams<f32>, 12, loc: 0, scale: 4, shape: 8 };
        layout! { RmExtremeLMoments<f64>, 32, l1: 0, l2: 8, l3: 16, t3: 24 };
        layout! { RmExtremeLMoments<f32>, 16, l1: 0, l2: 4, l3: 8, t3: 12 };
        let (loc, scale, shape) = (1.0, 2.0, 3.0);
        let p = params_of(&Params { loc, scale, shape });
        assert_eq!(
            [p.loc, p.scale, p.shape].map(f64::to_bits),
            [1.0, 2.0, 3.0].map(f64::to_bits)
        );
    }
    fn dirty_detail() -> RmExtremeErrorDetail {
        RmExtremeErrorDetail {
            code: -1,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn check_text(bytes: &[c_char], text: &str) {
        let capacity = bytes.len();
        let bytes = bytes.iter().flat_map(|b| b.to_ne_bytes());
        assert!(bytes.clone().take(text.len()).eq(text.bytes()));
        assert!(bytes.skip(text.len()).all(|b| b == 0));
        assert!(text.len() < capacity);
    }
    fn check_detail(d: &RmExtremeErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        check_text(&d.field, field);
        check_text(&d.reason, reason);
    }
    #[test]
    fn detail_layout_and_bits() {
        layout! { RmExtremeErrorDetail, 208, code: 0, set: 4, expected: 8, found: 16,
        index: 24, expected_value: 32, found_value: 40, field: 48, reason: 80 };
        assert_eq!(
            [
                RM_EXTREME_DETAIL_EXPECTED,
                RM_EXTREME_DETAIL_FOUND,
                RM_EXTREME_DETAIL_INDEX,
                RM_EXTREME_DETAIL_EXPECTED_VALUE,
                RM_EXTREME_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }
    macro_rules! failed {
    ($t:ty, $f:ident, $want:expr, $field:expr, $reason:expr, $($arg:expr),+) => {{
        let mut out: $t = 123.0;
        let mut d = dirty_detail();
        // SAFETY: out and d are separate aligned writable values.
        let status = unsafe { $f($($arg,)+ &raw mut out, &raw mut d) };
        assert_eq!(status, $want);
        assert_eq!(out.to_bits(), <$t>::to_bits(123.0));
        check_detail(&d, $want, $field, $reason);
        // SAFETY: out is writable and a null detail is allowed.
        let status = unsafe { $f($($arg,)+ &raw mut out, core::ptr::null_mut()) };
        assert_eq!(status, $want);
        assert_eq!(out.to_bits(), <$t>::to_bits(123.0));
        d
    }};
}
    macro_rules! detail_calls {
        ($test:ident, $t:ty, $pdf:ident, $q:ident, $mean:ident, $lm:ident) => {
            #[test]
            fn $test() {
                let mut d = failed! { $t, $pdf, 769, "scale", "must be finite and greater than 0", 0.5, 0.0, 0.0, 0.1 };
                let mut out: $t = 123.0;
                // SAFETY: out and d are separate aligned writable values.
                let status = unsafe { $pdf(0.5, 0.0, 1.0, 0.1, &raw mut out, &raw mut d) };
                assert_eq!(status, 0);
                check_detail(&d, 0, "", "");
                failed! { $t, $q, 257, "p", "must be finite, at least 0 and at most 1", 1.5, 0.0, 1.0, 0.1 };
                failed! { $t, $mean, 2, "", "the mean is infinite for shape >= 1", 0.0, 1.0, 1.0 };
                for with_detail in [true, false] {
                    let mut d = dirty_detail();
                    let detail = if with_detail {
                        &raw mut d
                    } else {
                        core::ptr::null_mut()
                    };
                    // SAFETY: null out is supported; detail is null or separate writable storage.
                    let status = unsafe { $pdf(0.5, 0.0, 0.0, 0.1, core::ptr::null_mut(), detail) };
                    assert_eq!(status, 1284);
                    if with_detail {
                        check_detail(&d, 1284, "out", "the pointer is null");
                    }
                    d = dirty_detail();
                    // SAFETY: null out is supported; detail still points to d or is null.
                    let status = unsafe { $lm(0.0, 1.0, 0.1, core::ptr::null_mut(), detail) };
                    assert_eq!(status, 1028);
                    if with_detail {
                        check_detail(&d, 1028, "out", "the pointer is null");
                    }
                }
            }
        };
    }
    detail_calls! { details_f64, f64, rm_extreme_gev_pdf, rm_extreme_gev_quantile, rm_extreme_gev_mean, rm_extreme_gev_l_moments }
    detail_calls! { details_f32, f32, rm_extreme_gev_pdf_f32, rm_extreme_gev_quantile_f32, rm_extreme_gev_mean_f32, rm_extreme_gev_l_moments_f32 }
    #[test]
    fn fault_mapping_and_text_boundaries() {
        for (e, inputs, code, field) in [
            (
                Error::InvalidInput {
                    name: "threshold",
                    reason: "r",
                },
                &["data", "data_len", "threshold", "out"][..],
                769,
                "threshold",
            ),
            (
                Error::InvalidInput {
                    name: "none",
                    reason: "r",
                },
                &["x"][..],
                1,
                "none",
            ),
            (Error::NoValue { reason: "r" }, &[][..], 2, ""),
            (Error::NoConvergence { reason: "r" }, &[][..], 3, ""),
        ] {
            check_detail(&fault_of(&e, inputs).detail(), code, field, "r");
        }
        for (text, truncated) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let d = Fault {
                code: 1,
                field: text,
                reason: text,
            }
            .detail();
            check_detail(&d, 1, truncated, text);
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn independent_thread_details() {
        std::thread::scope(|scope| {
            for (case, field, want) in [
                (0, "scale", 769),
                (1, "p", 257),
                (2, "out", 1284),
                (3, "", 2),
            ] {
                scope.spawn(move || {
                    let mut d = dirty_detail();
                    let mut out = 123.0;
                    let mut out32 = 123.0;
                    let status = match case {
                        // SAFETY: out and d are separate writable values.
                        0 => unsafe {
                            rm_extreme_gev_pdf(0.5, 0.0, 0.0, 0.1, &raw mut out, &raw mut d)
                        },
                        // SAFETY: out32 and d are separate writable values.
                        1 => unsafe {
                            rm_extreme_gev_quantile_f32(
                                1.5,
                                0.0,
                                1.0,
                                0.1,
                                &raw mut out32,
                                &raw mut d,
                            )
                        },
                        // SAFETY: null out is supported and d is writable.
                        2 => unsafe {
                            rm_extreme_gev_pdf_f32(
                                0.5,
                                0.0,
                                1.0,
                                0.1,
                                core::ptr::null_mut(),
                                &raw mut d,
                            )
                        },
                        // SAFETY: out and d are separate writable values.
                        _ => unsafe {
                            rm_extreme_gev_mean(0.0, 1.0, 1.0, &raw mut out, &raw mut d)
                        },
                    };
                    assert_eq!((status, d.code), (want, want));
                    check_text(&d.field, field);
                });
            }
        });
    }

    macro_rules! compare {
        ($f:ident, $marker:expr, $expected:expr, $bits:expr, [$($name:literal),*], $($arg:expr),*) => {{
            let marker = $marker;
            let mut out = marker;
            // SAFETY: inputs live through the call; out is separate writable storage.
            let status = unsafe { $f($($arg,)* &raw mut out, core::ptr::null_mut()) };
            match $expected {
                Ok(expected) => { assert_eq!(status, 0); assert_eq!(($bits)(out), ($bits)(expected)); }
                Err(e) => { assert_eq!(status, error_code(&e, &[$($name),*])); assert_eq!(out, marker); }
            }
        }};
    }
    macro_rules! gradients {
        ($t:ty, $f:ident, $expected:expr, $want:expr, $nulls:expr, $($arg:expr),+) => {{
            let mut a: $t = 123.0; let mut b: $t = 123.0; let mut c: $t = 123.0;
            let mut pointers = [&raw mut a, &raw mut b, &raw mut c];
            for (p, null) in pointers.iter_mut().zip($nulls) { if null { *p = core::ptr::null_mut(); } }
            let [pa,pb,pc] = pointers;
            // SAFETY: outputs are separate live values or null pointers supported by the boundary.
            let status = unsafe { $f($($arg,)+ pa,pb,pc,core::ptr::null_mut()) };
            assert_eq!(status, $want);
            if status == 0 { assert_eq!(Some([a,b,c].map(<$t>::to_bits)), $expected.ok().map(|g: [$t;3]| g.map(<$t>::to_bits))); }
            else { assert_eq!([a,b,c].map(<$t>::to_bits), [123.0;3].map(<$t>::to_bits)); }
        }};
    }
    macro_rules! null_call {
        ($f:ident, $want:expr, $($arg:expr),+) => {{
            // SAFETY: null outputs are rejected and all nonnull input arrays are live.
            let status = unsafe { $f($($arg,)+ core::ptr::null_mut(),core::ptr::null_mut()) };
            assert_eq!(status,$want);
        }};
    }
    macro_rules! fit_sample_tests {
        ($mod:ident, $t:ty, $($export:ident as $local:ident),+ $(,)?) => {
            mod $mod {
                use super::*;
                use super::super::{$($export as $local),+};
                use ricemath_extreme::{sample, pwm_fit, gev_mle, gpd_mle, likelihood, return_level, threshold};
                #[test]
                fn core_bits_and_examples() {
                    let data: [$t; 10] = [1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0,10.0];
                    let p = data.as_ptr();
                    let marker = RmExtremeParams { loc: 123.0, scale: 123.0, shape: 123.0 };
                    let bits = |p: RmExtremeParams<$t>| [p.loc,p.scale,p.shape].map(<$t>::to_bits);
                    compare! { gpwm, marker, pwm_fit::gev_fit_pwm(&data).map(|p| params_of(&p)), bits, ["data","data_len","out"], p, 10 };
                    compare! { ppwm, marker, pwm_fit::gpd_fit_pwm(&data, 0.5).map(|p| params_of(&p)), bits, ["data","data_len","threshold","out"], p, 10, 0.5 };
                    compare! { gmle, marker, gev_mle::gev_fit_mle(&data).map(|p| params_of(&p)), bits, ["data","data_len","out"], p, 10 };
                    compare! { pmle, marker, gpd_mle::gpd_fit_mle(&data, 0.5).map(|p| params_of(&p)), bits, ["data","data_len","threshold","out"], p, 10, 0.5 };
                    let marker = RmExtremeLMoments { l1: 123.0, l2: 123.0, l3: 123.0, t3: 123.0 };
                    compare! { slm, marker, sample::sample_l_moments(&data).map(|m| l_moments_of(&m)), |m: RmExtremeLMoments<$t>| [m.l1,m.l2,m.l3,m.t3].map(<$t>::to_bits), ["data","data_len","out"], p, 10 };
                    compare! { gll, 123.0, likelihood::gev_log_likelihood(&data,5.0,3.0,0.1), <$t>::to_bits, ["data","data_len","loc","scale","shape","out"], p,10,5.0,3.0,0.1 };
                    compare! { pll, 123.0, likelihood::gpd_log_likelihood(&data,0.5,3.0,0.1), <$t>::to_bits, ["data","data_len","threshold","scale","shape","out"], p,10,0.5,3.0,0.1 };
                    compare! { excess, 123.0, threshold::mean_excess(&data,5.0), <$t>::to_bits, [], p,10,5.0 };
                    compare! { grl, 123.0, return_level::gev_return_level::<$t>(100.0,0.0,1.0,0.1), <$t>::to_bits, [], 100.0,0.0,1.0,0.1 };
                    compare! { prl, 123.0, return_level::gpd_return_level::<$t>(1000.0,0.05,2.0,1.5,0.2), <$t>::to_bits, [], 1000.0,0.05,2.0,1.5,0.2 };
                    compare! { pexcess, 123.0, threshold::gpd_mean_excess::<$t>(3.0,2.0,1.5,0.2), <$t>::to_bits, [], 3.0,2.0,1.5,0.2 };
                    let cov: [[$t;3];3] = [[0.3,0.0,0.0],[0.0,0.2,0.0],[0.0,0.0,0.1]];
                    compare! { gvar, 123.0, return_level::gev_return_level_variance(100.0,0.0,1.0,0.1,&cov), <$t>::to_bits, [], 100.0,0.0,1.0,0.1,cov.as_ptr().cast() };
                    compare! { pvar, 123.0, return_level::gpd_return_level_variance(1000.0,0.05,2.0,1.5,0.2,&cov), <$t>::to_bits, [], 1000.0,0.05,2.0,1.5,0.2,cov.as_ptr().cast() };
                    gradients! { $t, ggrad, return_level::gev_return_level_gradient::<$t>(100.0,0.0,1.0,0.1), 0, [false;3], 100.0,0.0,1.0,0.1 };
                    gradients! { $t, pgrad, return_level::gpd_return_level_gradient::<$t>(1000.0,0.05,2.0,1.5,0.2), 0, [false;3], 1000.0,0.05,2.0,1.5,0.2 };
                    compare! { excess, 123.0, Ok::<$t,Error>(2.5), <$t>::to_bits, [], [1.0,2.0,3.0,6.0].as_ptr(),4,2.0 };
                    compare! { prl, 123.0, Ok::<$t,Error>(2.0), <$t>::to_bits, [], 4.0,0.25,2.0,1.5,0.4 };
                    gradients! { $t, pgrad, Ok::<_,Error>([6.0,0.0,0.0]), 0, [false;3], 4.0,0.25,2.0,1.5,0.4 };
                    let a: [$t;9] = [1.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0];
                    compare! { gvar, 123.0, Ok::<$t,Error>(1.0), <$t>::to_bits, [], 100.0,0.0,1.0,0.0,a.as_ptr() };
                    compare! { pvar, 123.0, Ok::<$t,Error>(36.0), <$t>::to_bits, [], 4.0,0.25,2.0,1.5,0.4,a.as_ptr() };
                }
                #[test]
                fn errors_preserve_outputs_and_details() {
                    let data: [$t;10] = [1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0,10.0];
                    let p = data.as_ptr(); let null = core::ptr::null_mut();
                    let lm = RmExtremeLMoments { l1:123.0,l2:123.0,l3:123.0,t3:123.0 };
                    for (ptr,n,want) in [([3.0,1.0,2.0].as_ptr(),3,257),([2.0;3].as_ptr(),3,2),(p,0,257),(null,0,260),(null,3,260)] {
                        failure! { slm, lm, want, ptr,n };
                    }
                    let pm = RmExtremeParams { loc:123.0,scale:123.0,shape:123.0 };
                    failure! { gpwm, pm, 257, p,2 };
                    failure! { ppwm, pm, 257, p,10,1.5 };
                    failure! { ppwm, pm, 769, p,10,<$t>::NAN };
                    failure! { excess, 123.0, 2, p,10,100.0 };
                    for (loc,scale,shape,want) in [(<$t>::NAN,3.0,0.1,769),(5.0,0.0,0.1,1025),(5.0,3.0,<$t>::NAN,1281)] { failure! { gll, 123.0, want, p,10,loc,scale,shape }; }
                    failure! { grl, 123.0, 257, 1.0,0.0,1.0,0.1 };
                    failure! { prl, 123.0, 513, 100.0,0.0,2.0,1.5,0.2 };
                    failure! { prl, 123.0, 769, 100.0,0.05,<$t>::NAN,1.5,0.2 };
                    failure! { pexcess, 123.0, 257, 1.0,2.0,1.5,0.2 };
                    failure! { pexcess, 123.0, 513, 3.0,<$t>::NAN,1.5,0.2 };
                    gradients! { $t, ggrad, Ok::<_,Error>([0.0;3]), 257, [false;3], 1.0,0.0,1.0,0.1 };
                    gradients! { $t, ggrad, Ok::<_,Error>([0.0;3]), 769, [false;3], 100.0,0.0,0.0,0.1 };
                    for (nulls,want) in [([true,false,false],1284),([false,true,false],1540),([false,false,true],1796),([true;3],1284)] {
                        gradients! { $t, ggrad, Ok::<_,Error>([0.0;3]), want, nulls, 100.0,0.0,1.0,0.1 };
                    }
                    gradients! { $t, ggrad, Ok::<_,Error>([0.0;3]), 1284, [true;3], 1.0,0.0,1.0,0.1 };
                    for (rate,threshold,want) in [(0.0,2.0,513),(0.05,<$t>::NAN,769),(0.05,0.0,2)] {
                        gradients! { $t, pgrad, Ok::<_,Error>([0.0;3]), want, [false;3], 10.0,rate,threshold,1.0,0.1 };
                    }
                    for (nulls,want) in [([true,false,false],1540),([false,true,false],1796),([false,false,true],2052)] {
                        gradients! { $t, pgrad, Ok::<_,Error>([0.0;3]), want, nulls, 100.0,0.05,2.0,1.5,0.2 };
                    }
                    for (first,off,wg,wp) in [(1.0,1.0,1281,1537),(<$t>::NAN,0.0,1281,1537),(-1.0,0.0,2,2)] {
                        let cov = [first,off,0.0,0.0,0.0,0.0,0.0,0.0,0.0];
                        failure! { gvar, 123.0, wg, 100.0,0.0,1.0,0.0,cov.as_ptr() };
                        failure! { pvar, 123.0, wp, 100.0,0.5,0.0,2.0,0.0,cov.as_ptr() };
                    }
                    for with_detail in [false,true] {
                        let mut d = dirty_detail(); let detail = if with_detail { &raw mut d } else { core::ptr::null_mut() };
                        let mut out = lm;
                        // SAFETY: data is live; out and detail are separate writable storage.
                        let status = unsafe { slm([3.0,1.0,2.0].as_ptr(),3,&raw mut out,detail) };
                        assert_eq!(status,257); assert_eq!(out,lm);
                        if with_detail { check_detail(&d,257,"data","must be sorted ascending"); }
                        d = dirty_detail();
                        // SAFETY: null data is rejected; out and detail are valid.
                        let status = unsafe { slm(null,3,&raw mut out,detail) };
                        assert_eq!(status,260); assert_eq!(out,lm);
                        if with_detail { check_detail(&d,260,"data","the pointer is null"); }
                        let mut value: $t = 123.0; d = dirty_detail();
                        // SAFETY: cov has nine live values; value and detail are separate writable storage.
                        let status = unsafe { gvar(100.0,0.0,1.0,0.0,[1.0,1.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0].as_ptr(),&raw mut value,detail) };
                        assert_eq!(status,1281); assert_eq!(value.to_bits(),<$t>::to_bits(123.0));
                        if with_detail { check_detail(&d,1281,"cov","must be finite and symmetric"); }
                        let mut other: $t = 123.0; d = dirty_detail();
                        // SAFETY: outputs are separate live values or a supported null pointer.
                        let status = unsafe { ggrad(100.0,0.0,1.0,0.1,&raw mut value,&raw mut other,null,detail) };
                        assert_eq!(status,1796); assert_eq!([value,other],[123.0;2]);
                        if with_detail { check_detail(&d,1796,"out_shape","the pointer is null"); }
                    }
                    null_call! { slm,772,p,10 }; null_call! { slm,260,null,0 };
                    null_call! { ppwm,1028,p,10,0.5 }; null_call! { gll,1540,p,10,5.0,3.0,0.1 };
                    null_call! { prl,1540,100.0,0.05,2.0,1.5,0.2 };
                    for cov in [null,[1.0;9].as_ptr()] {
                        null_call! { gvar,if cov.is_null() {1284} else {1540},100.0,0.0,1.0,0.0,cov };
                        null_call! { pvar,if cov.is_null() {1540} else {1796},100.0,0.5,0.0,2.0,0.0,cov };
                    }
                    failure! { gvar,123.0,1284,100.0,0.0,1.0,0.0,null };
                    failure! { pvar,123.0,1540,100.0,0.5,0.0,2.0,0.0,null };
                }
            }
        };
    }
    fit_sample_tests! { fits_f64, f64, rm_extreme_sample_l_moments as slm, rm_extreme_gev_fit_pwm as gpwm, rm_extreme_gpd_fit_pwm as ppwm, rm_extreme_gev_fit_mle as gmle, rm_extreme_gpd_fit_mle as pmle, rm_extreme_gev_log_likelihood as gll, rm_extreme_gpd_log_likelihood as pll, rm_extreme_mean_excess as excess, rm_extreme_gev_return_level as grl, rm_extreme_gpd_return_level as prl, rm_extreme_gpd_mean_excess as pexcess, rm_extreme_gev_return_level_gradient as ggrad, rm_extreme_gpd_return_level_gradient as pgrad, rm_extreme_gev_return_level_variance as gvar, rm_extreme_gpd_return_level_variance as pvar }
    fit_sample_tests! { fits_f32, f32, rm_extreme_sample_l_moments_f32 as slm, rm_extreme_gev_fit_pwm_f32 as gpwm, rm_extreme_gpd_fit_pwm_f32 as ppwm, rm_extreme_gev_fit_mle_f32 as gmle, rm_extreme_gpd_fit_mle_f32 as pmle, rm_extreme_gev_log_likelihood_f32 as gll, rm_extreme_gpd_log_likelihood_f32 as pll, rm_extreme_mean_excess_f32 as excess, rm_extreme_gev_return_level_f32 as grl, rm_extreme_gpd_return_level_f32 as prl, rm_extreme_gpd_mean_excess_f32 as pexcess, rm_extreme_gev_return_level_gradient_f32 as ggrad, rm_extreme_gpd_return_level_gradient_f32 as pgrad, rm_extreme_gev_return_level_variance_f32 as gvar, rm_extreme_gpd_return_level_variance_f32 as pvar }
}
