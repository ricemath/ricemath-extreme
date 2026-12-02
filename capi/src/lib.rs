//! Stateless C boundary for extreme value distributions and moments.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_extreme::{Error, Float, LMoments, Params, gev, gpd, lmoments, moments};

// The core functions return errors and do not panic; a static library is the last Rust
// artifact of a firmware image, so it must hold the handler; firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_EXTREME_OK: i32 = 0;
/// Invalid input (Error::InvalidInput).
pub const RM_EXTREME_INVALID_INPUT: i32 = 1;
/// No finite value (Error::NoValue).
pub const RM_EXTREME_NO_VALUE: i32 = 2;
/// Iteration did not converge (Error::NoConvergence).
pub const RM_EXTREME_NO_CONVERGENCE: i32 = 3;
/// Null caller pointer.
pub const RM_EXTREME_NULL_POINTER: i32 = 4;
/// Caught Rust panic.
pub const RM_EXTREME_PANIC: i32 = 5;
/// Core error variant unknown to this version.
pub const RM_EXTREME_UNKNOWN_ERROR: i32 = 6;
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
/// C layout of the core LMoments output.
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
    RmExtremeParams {
        loc: p.loc,
        scale: p.scale,
        shape: p.shape,
    }
}
/// Copies core L-moments to the C output layout.
#[must_use]
pub fn l_moments_of<T: Float>(m: &LMoments<T>) -> RmExtremeLMoments<T> {
    RmExtremeLMoments {
        l1: m.l1,
        l2: m.l2,
        l3: m.l3,
        t3: m.t3,
    }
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
    if pointer.is_null() {
        Err(Fail::Null(name))
    } else {
        Ok(())
    }
}
fn finish(params: &[&str], body: impl FnOnce() -> Result<(), Fail>) -> i32 {
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(body)) {
        Ok(result) => result,
        Err(_) => return RM_EXTREME_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = body();
    match result {
        Ok(()) => RM_EXTREME_OK,
        Err(Fail::Null(name)) => code(RM_EXTREME_NULL_POINTER, name, params),
        Err(Fail::Core(e)) => error_code(&e, params),
    }
}
macro_rules! numbers {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        numbers! { @one $doc, $f, f64, $module::$core, $($arg),+ }
        numbers! { @one $doc, $f32, f32, $module::$core, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// A nonnull `out` must be aligned, writable and exclusively accessible for one output value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $t,)+ out: *mut $t) -> i32 {
            finish(&[$(stringify!($arg),)+ "out"], || {
                not_null("out", out)?;
                let value = $module::$core($($arg),+)?;
                // SAFETY: null was rejected; the caller guarantees aligned, exclusive writable storage.
                unsafe { out.write(value); }
                Ok(())
            })
        }
    };
}
macro_rules! l_moments {
    ($doc:literal, $f:ident, $f32:ident, $module:ident::$core:ident, $($arg:ident),+) => {
        l_moments! { @one $doc, $f, f64, $module::$core, $($arg),+ }
        l_moments! { @one $doc, $f32, f32, $module::$core, $($arg),+ }
    };
    (@one $doc:literal, $f:ident, $t:ty, $module:ident::$core:ident, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// A nonnull `out` must be aligned, writable and exclusively accessible for one output value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $t,)+ out: *mut RmExtremeLMoments<$t>) -> i32 {
            finish(&[$(stringify!($arg),)+ "out"], || {
                not_null("out", out)?;
                let value = $module::$core($($arg),+)?;
                // SAFETY: null was rejected; the caller guarantees aligned, exclusive writable storage.
                unsafe { out.write(l_moments_of(&value)); }
                Ok(())
            })
        }
    };
}
numbers! { "The GEV pdf in inverse data units.", rm_extreme_gev_pdf, rm_extreme_gev_pdf_f32, gev::gev_pdf, x, loc, scale, shape }
numbers! { "The GEV ln_pdf in log inverse data units.", rm_extreme_gev_ln_pdf, rm_extreme_gev_ln_pdf_f32, gev::gev_ln_pdf, x, loc, scale, shape }
numbers! { "The GEV cdf in unitless probability.", rm_extreme_gev_cdf, rm_extreme_gev_cdf_f32, gev::gev_cdf, x, loc, scale, shape }
numbers! { "The GEV sf in unitless probability.", rm_extreme_gev_sf, rm_extreme_gev_sf_f32, gev::gev_sf, x, loc, scale, shape }
numbers! { "The GEV quantile in data units.", rm_extreme_gev_quantile, rm_extreme_gev_quantile_f32, gev::gev_quantile, p, loc, scale, shape }
numbers! { "The GPD pdf in inverse data units.", rm_extreme_gpd_pdf, rm_extreme_gpd_pdf_f32, gpd::gpd_pdf, x, loc, scale, shape }
numbers! { "The GPD ln_pdf in log inverse data units.", rm_extreme_gpd_ln_pdf, rm_extreme_gpd_ln_pdf_f32, gpd::gpd_ln_pdf, x, loc, scale, shape }
numbers! { "The GPD cdf in unitless probability.", rm_extreme_gpd_cdf, rm_extreme_gpd_cdf_f32, gpd::gpd_cdf, x, loc, scale, shape }
numbers! { "The GPD sf in unitless probability.", rm_extreme_gpd_sf, rm_extreme_gpd_sf_f32, gpd::gpd_sf, x, loc, scale, shape }
numbers! { "The GPD quantile in data units.", rm_extreme_gpd_quantile, rm_extreme_gpd_quantile_f32, gpd::gpd_quantile, p, loc, scale, shape }
numbers! { "The GEV mean in data units.", rm_extreme_gev_mean, rm_extreme_gev_mean_f32, moments::gev_mean, loc, scale, shape }
numbers! { "The GEV variance in squared data units.", rm_extreme_gev_variance, rm_extreme_gev_variance_f32, moments::gev_variance, loc, scale, shape }
numbers! { "The GPD mean in data units.", rm_extreme_gpd_mean, rm_extreme_gpd_mean_f32, moments::gpd_mean, loc, scale, shape }
numbers! { "The GPD variance in squared data units.", rm_extreme_gpd_variance, rm_extreme_gpd_variance_f32, moments::gpd_variance, loc, scale, shape }
l_moments! { "The GEV L-moments in data units and unitless L-skewness.", rm_extreme_gev_l_moments, rm_extreme_gev_l_moments_f32, lmoments::gev_l_moments, loc, scale, shape }
l_moments! { "The GPD L-moments in data units and unitless L-skewness.", rm_extreme_gpd_l_moments, rm_extreme_gpd_l_moments_f32, lmoments::gpd_l_moments, loc, scale, shape }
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
        let mut output = bytes.as_mut_slice();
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
#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! precision {
        ($test:ident, $t:ty, $($c:ident => $r:path, [$($v:expr),*];)*) => {
            #[test]
            fn $test() {
                $(for shape in [-0.2, 0.0, 0.3] {
                    for value in [$($v),*] {
                        let mut out: $t = 123.0;
                        let expected = $r(value, 0.0, 1.0, shape);
                        // SAFETY: out is a live, aligned, exclusively borrowed scalar.
                        let status = unsafe { $c(value, 0.0, 1.0, shape, &raw mut out) };
                        match expected {
                            Ok(v) => { assert_eq!(status, 0); assert_eq!(out.to_bits(), v.to_bits()); }
                            Err(e) => { assert_eq!(status, error_code(&e, &["x", "loc", "scale", "shape", "out"])); assert_eq!(out.to_bits(), <$t>::to_bits(123.0)); }
                        }
                    }
                })*
            }
        };
    }
    precision! { scalar_f64, f64,
        rm_extreme_gev_pdf => gev::gev_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_ln_pdf => gev::gev_ln_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_cdf => gev::gev_cdf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_sf => gev::gev_sf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_quantile => gev::gev_quantile, [0.0, 0.25, 0.9];
        rm_extreme_gpd_pdf => gpd::gpd_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_ln_pdf => gpd::gpd_ln_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_cdf => gpd::gpd_cdf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_sf => gpd::gpd_sf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_quantile => gpd::gpd_quantile, [0.0, 0.25, 0.9];
    }
    precision! { scalar_f32, f32,
        rm_extreme_gev_pdf_f32 => gev::gev_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_ln_pdf_f32 => gev::gev_ln_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_cdf_f32 => gev::gev_cdf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_sf_f32 => gev::gev_sf, [-1.0, 0.25, 2.5];
        rm_extreme_gev_quantile_f32 => gev::gev_quantile, [0.0, 0.25, 0.9];
        rm_extreme_gpd_pdf_f32 => gpd::gpd_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_ln_pdf_f32 => gpd::gpd_ln_pdf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_cdf_f32 => gpd::gpd_cdf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_sf_f32 => gpd::gpd_sf, [-1.0, 0.25, 2.5];
        rm_extreme_gpd_quantile_f32 => gpd::gpd_quantile, [0.0, 0.25, 0.9];
    }
    macro_rules! moments_test {
        ($test:ident, $t:ty, $mean:ident, $var:ident, $gm:ident, $gv:ident, $lm:ident, $gl:ident) => {
            #[test]
            fn $test() {
                for shape in [-0.2, 0.0, 0.3] {
                    let c: [unsafe extern "C" fn($t, $t, $t, *mut $t) -> i32; 2] = [$mean, $var];
                    let r: [fn($t, $t, $t) -> Result<$t, Error>; 2] = [moments::$gm, moments::$gv];
                    for (c, r) in c.into_iter().zip(r) {
                        let mut out: $t = 123.0;
                        // SAFETY: out is live, aligned and writable.
                        assert_eq!(unsafe { c(0.0, 1.0, shape, &raw mut out) }, 0);
                        assert_eq!(
                            Some(out.to_bits()),
                            r(0.0, 1.0, shape).ok().map(<$t>::to_bits)
                        );
                    }
                    let mut out = RmExtremeLMoments {
                        l1: 123.0,
                        l2: 123.0,
                        l3: 123.0,
                        t3: 123.0,
                    };
                    // SAFETY: out is live, aligned and writable.
                    assert_eq!(unsafe { $lm(0.0, 1.0, shape, &raw mut out) }, 0);
                    let expected = lmoments::$gl::<$t>(0.0, 1.0, shape).map(|m| {
                        [
                            m.l1.to_bits(),
                            m.l2.to_bits(),
                            m.l3.to_bits(),
                            m.t3.to_bits(),
                        ]
                    });
                    assert_eq!(
                        Ok([
                            out.l1.to_bits(),
                            out.l2.to_bits(),
                            out.l3.to_bits(),
                            out.t3.to_bits()
                        ]),
                        expected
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
            let mut out = $marker;
            // SAFETY: out is a live, aligned, exclusively borrowed output.
            assert_eq!(unsafe { $fun($($arg,)* &raw mut out) }, $want);
            assert_eq!(out, $marker);
        }};
    }
    #[test]
    fn errors_preserve_outputs() {
        failure! { rm_extreme_gev_pdf, 123.0, 257, f64::NAN, 0.0, 1.0, 0.0 };
        failure! { rm_extreme_gev_pdf, 123.0, 513, 0.0, f64::INFINITY, 1.0, 0.0 };
        failure! { rm_extreme_gev_pdf, 123.0, 769, 0.0, 0.0, 0.0, 0.0 };
        failure! { rm_extreme_gev_pdf, 123.0, 1025, 0.0, 0.0, 1.0, f64::NAN };
        failure! { rm_extreme_gev_quantile, 123.0, 257, 1.5, 0.0, 1.0, 0.0 };
        failure! { rm_extreme_gev_mean, 123.0, 257, f64::NAN, 1.0, 0.0 };
        failure! { rm_extreme_gpd_l_moments, RmExtremeLMoments { l1: 123.0, l2: 123.0, l3: 123.0, t3: 123.0 }, 257, f64::NAN, 1.0, 0.0 };
        failure! { rm_extreme_gev_mean, 123.0, 513, 0.0, 0.0, 0.0 };
        failure! { rm_extreme_gpd_l_moments, RmExtremeLMoments { l1: 123.0, l2: 123.0, l3: 123.0, t3: 123.0 }, 513, 0.0, 0.0, 0.0 };
        failure! { rm_extreme_gev_mean, 123.0, 769, 0.0, 1.0, f64::INFINITY };
        failure! { rm_extreme_gpd_l_moments, RmExtremeLMoments { l1: 123.0, l2: 123.0, l3: 123.0, t3: 123.0 }, 769, 0.0, 1.0, f64::INFINITY };
        failure! { rm_extreme_gev_quantile, 123.0, 2, 1.0, 0.0, 1.0, 0.1 };
        failure! { rm_extreme_gev_ln_pdf, 123.0, 2, -20.0, 0.0, 1.0, 0.5 };
        failure! { rm_extreme_gev_mean, 123.0, 2, 0.0, 1.0, 1.0 };
        failure! { rm_extreme_gev_variance, 123.0, 2, 0.0, 1.0, 0.5 };
        // SAFETY: null is explicitly supported and rejected before dereferencing.
        assert_eq!(
            unsafe { rm_extreme_gev_pdf(0.0, 0.0, 1.0, 0.0, core::ptr::null_mut()) },
            1284
        );
        // SAFETY: null is explicitly supported and rejected before dereferencing.
        assert_eq!(
            unsafe { rm_extreme_gev_pdf(0.0, 0.0, 0.0, 0.0, core::ptr::null_mut()) },
            1284
        );
        // SAFETY: null is explicitly supported and rejected before dereferencing.
        assert_eq!(
            unsafe { rm_extreme_gev_mean(0.0, 1.0, 0.0, core::ptr::null_mut()) },
            1028
        );
        // SAFETY: null is explicitly supported and rejected before dereferencing.
        assert_eq!(
            unsafe { rm_extreme_gev_l_moments(0.0, 1.0, 0.0, core::ptr::null_mut()) },
            1028
        );
        failure! { rm_extreme_gev_pdf_f32, 123.0, 257, f32::NAN, 0.0, 1.0, 0.0 };
        failure! { rm_extreme_gev_pdf_f32, 123.0, 513, 0.0, f32::INFINITY, 1.0, 0.0 };
        failure! { rm_extreme_gev_pdf_f32, 123.0, 769, 0.0, 0.0, 0.0, 0.0 };
        failure! { rm_extreme_gev_pdf_f32, 123.0, 1025, 0.0, 0.0, 1.0, f32::NAN };
        failure! { rm_extreme_gev_quantile_f32, 123.0, 257, 1.5, 0.0, 1.0, 0.0 };
        failure! { rm_extreme_gev_mean_f32, 123.0, 257, f32::NAN, 1.0, 0.0 };
        failure! { rm_extreme_gpd_l_moments_f32, RmExtremeLMoments { l1: 123.0, l2: 123.0, l3: 123.0, t3: 123.0 }, 257, f32::NAN, 1.0, 0.0 };
        failure! { rm_extreme_gev_mean_f32, 123.0, 513, 0.0, 0.0, 0.0 };
        failure! { rm_extreme_gpd_l_moments_f32, RmExtremeLMoments { l1: 123.0, l2: 123.0, l3: 123.0, t3: 123.0 }, 513, 0.0, 0.0, 0.0 };
        failure! { rm_extreme_gev_mean_f32, 123.0, 769, 0.0, 1.0, f32::INFINITY };
        failure! { rm_extreme_gpd_l_moments_f32, RmExtremeLMoments { l1: 123.0, l2: 123.0, l3: 123.0, t3: 123.0 }, 769, 0.0, 1.0, f32::INFINITY };
        failure! { rm_extreme_gev_quantile_f32, 123.0, 2, 1.0, 0.0, 1.0, 0.1 };
        failure! { rm_extreme_gev_ln_pdf_f32, 123.0, 2, -20.0, 0.0, 1.0, 0.5 };
        failure! { rm_extreme_gev_mean_f32, 123.0, 2, 0.0, 1.0, 1.0 };
        failure! { rm_extreme_gev_variance_f32, 123.0, 2, 0.0, 1.0, 0.5 };
        // SAFETY: null is explicitly supported and rejected before dereferencing.
        assert_eq!(
            unsafe { rm_extreme_gev_pdf_f32(0.0, 0.0, 1.0, 0.0, core::ptr::null_mut()) },
            1284
        );
        // SAFETY: null is explicitly supported and rejected before dereferencing.
        assert_eq!(
            unsafe { rm_extreme_gev_pdf_f32(0.0, 0.0, 0.0, 0.0, core::ptr::null_mut()) },
            1284
        );
        // SAFETY: null is explicitly supported and rejected before dereferencing.
        assert_eq!(
            unsafe { rm_extreme_gev_mean_f32(0.0, 1.0, 0.0, core::ptr::null_mut()) },
            1028
        );
        // SAFETY: null is explicitly supported and rejected before dereferencing.
        assert_eq!(
            unsafe { rm_extreme_gev_l_moments_f32(0.0, 1.0, 0.0, core::ptr::null_mut()) },
            1028
        );
    }
    #[test]
    fn codes_and_text() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &["x"]), 3);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "none",
                    reason: "r"
                },
                &["x"]
            ),
            1
        );
        assert_eq!(code(1, "x", &["x", "x"]), 257);
        assert_eq!(rm_extreme_error_kind(1284), 4);
        for (c, text) in (0..).zip([
            c"ok",
            c"invalid_input",
            c"no_value",
            c"no_convergence",
            c"null_pointer",
            c"panic",
            c"unknown_error",
        ]) {
            // SAFETY: the function returns a static NUL-terminated string.
            assert_eq!(
                unsafe { core::ffi::CStr::from_ptr(rm_extreme_error_kind_name(c)) },
                text
            );
        }
        for (c, text) in [(1284, c"null_pointer"), (99, c"unknown")] {
            // SAFETY: the function returns a static NUL-terminated string.
            assert_eq!(
                unsafe { core::ffi::CStr::from_ptr(rm_extreme_error_kind_name(c)) },
                text
            );
        }
        // SAFETY: the version is a static NUL-terminated string.
        assert_eq!(
            unsafe { core::ffi::CStr::from_ptr(rm_extreme_version()) }.to_bytes(),
            ricemath_extreme::VERSION.as_bytes()
        );
    }
    #[cfg(feature = "std")]
    #[test]
    fn catches_panic() {
        assert_eq!(
            finish(&[], || {
                assert_eq!(RM_EXTREME_OK, RM_EXTREME_PANIC);
                Ok(())
            }),
            5
        );
    }
    #[test]
    fn layouts_and_conversion() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmExtremeParams<f64>>(), 24);
        assert_eq!(offset_of!(RmExtremeParams<f64>, loc), 0);
        assert_eq!(offset_of!(RmExtremeParams<f64>, scale), 8);
        assert_eq!(offset_of!(RmExtremeParams<f64>, shape), 16);
        assert_eq!(size_of::<RmExtremeLMoments<f64>>(), 32);
        assert_eq!(offset_of!(RmExtremeLMoments<f64>, l1), 0);
        assert_eq!(offset_of!(RmExtremeLMoments<f64>, l2), 8);
        assert_eq!(offset_of!(RmExtremeLMoments<f64>, l3), 16);
        assert_eq!(offset_of!(RmExtremeLMoments<f64>, t3), 24);
        assert_eq!(size_of::<RmExtremeParams<f32>>(), 12);
        assert_eq!(offset_of!(RmExtremeParams<f32>, loc), 0);
        assert_eq!(offset_of!(RmExtremeParams<f32>, scale), 4);
        assert_eq!(offset_of!(RmExtremeParams<f32>, shape), 8);
        assert_eq!(size_of::<RmExtremeLMoments<f32>>(), 16);
        assert_eq!(offset_of!(RmExtremeLMoments<f32>, l1), 0);
        assert_eq!(offset_of!(RmExtremeLMoments<f32>, l2), 4);
        assert_eq!(offset_of!(RmExtremeLMoments<f32>, l3), 8);
        assert_eq!(offset_of!(RmExtremeLMoments<f32>, t3), 12);
        assert_eq!(
            params_of(&Params {
                loc: 1.0,
                scale: 2.0,
                shape: 3.0
            }),
            RmExtremeParams {
                loc: 1.0,
                scale: 2.0,
                shape: 3.0
            }
        );
    }
}
