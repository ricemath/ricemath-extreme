//! Shared support for the optional measured C calls: layouts, note codes, validation and staging.
//! Nothing here is part of the plain header; `capi/include/ricemath_extreme_uncertain.h` declares it.
use super::Fault;
use core::ffi::{CStr, c_char};
use ricemath_extreme::Float;

/// Error kind for a standard deviation that is negative, infinite or NaN.
pub const RM_EXTREME_INVALID_STD_DEV: i32 = 7;
/// Note kind: a result near a limit of its method.
pub const RM_EXTREME_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: no value is available; value and `std_dev` are NaN.
pub const RM_EXTREME_NOTE_UNAVAILABLE: i32 = 2;

/// C layout of a measured input: `rm_measured` or `rm_measured_f32`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The value.
    pub value: T,
    /// The standard deviation, finite and not negative.
    pub std_dev: T,
}
/// C layout of a measured output: `rm_measured_out` or `rm_measured_out_f32`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Encodes a note: the kind alone when `position` is `None`, else kind + 256 * (position + 1).
#[must_use]
pub fn note_code(kind: i32, position: Option<i32>) -> i32 {
    position.map_or(kind, |p| kind + 256 * (p + 1))
}

/// Returns static text for a note: no issue, `near_limit` or unavailable, with the input position.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_extreme_note_text(note: i32) -> *const c_char {
    if note < 0 {
        return c"unknown note".as_ptr();
    }
    match (note & 255, note >> 8) {
        (0, 0) => c"no issue",
        (1, 0) => c"near_limit",
        (2, 0) => c"unavailable",
        (1, 1) => c"near_limit: input 0",
        (1, 2) => c"near_limit: input 1",
        (1, 3) => c"near_limit: input 2",
        (1, 4) => c"near_limit: input 3",
        (1, 5) => c"near_limit: input 4",
        (1, 6) => c"near_limit: input 5",
        (1, 7) => c"near_limit: input 6",
        (1, 8) => c"near_limit: input 7",
        (1, _) => c"near_limit: a later input",
        (2, 1) => c"unavailable: input 0",
        (2, 2) => c"unavailable: input 1",
        (2, 3) => c"unavailable: input 2",
        (2, 4) => c"unavailable: input 3",
        (2, 5) => c"unavailable: input 4",
        (2, 6) => c"unavailable: input 5",
        (2, 7) => c"unavailable: input 6",
        (2, 8) => c"unavailable: input 7",
        (2, _) => c"unavailable: a later input",
        _ => c"unknown note",
    }
    .as_ptr()
}

/// Checks the standard deviation of one measured input at a zero-based C parameter position.
///
/// # Errors
/// A [`Fault`] with kind 7, the position and field `std_dev` when it is negative, infinite or NaN.
pub fn check_std_dev<T: Float>(m: &RmMeasured<T>, position: i32) -> Result<(), Fault> {
    if m.std_dev.is_finite() && m.std_dev >= T::ZERO {
        Ok(())
    } else {
        Err(std_dev_fault(position))
    }
}

/// The fault for a bad standard deviation at a zero-based C parameter position.
#[must_use]
pub fn std_dev_fault(position: i32) -> Fault {
    Fault {
        code: note_code(RM_EXTREME_INVALID_STD_DEV, Some(position)),
        field: "std_dev",
        reason: "std_dev must be finite and not negative",
    }
}

/// Writes value, `std_dev` and note together to a nonnull output; a null output writes nothing.
///
/// # Safety
/// `out` is null or points to a live, aligned `RmMeasuredOut<T>` that no other thread uses.
pub unsafe fn stage_out<T: Float>(out: *mut RmMeasuredOut<T>, value: T, std_dev: T, note: i32) {
    if !out.is_null() {
        // SAFETY: the caller guarantees `out` is valid and exclusive when nonnull.
        unsafe {
            out.write(RmMeasuredOut {
                value,
                std_dev,
                note,
            });
        }
    }
}

/// The kind name for an error kind of this module, or `None`.
#[must_use]
pub fn kind_name(kind: i32) -> Option<&'static CStr> {
    (kind == RM_EXTREME_INVALID_STD_DEV).then_some(c"invalid_std_dev")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn text(note: i32) -> &'static str {
        // SAFETY: the function returns a static NUL-terminated string.
        unsafe { CStr::from_ptr(rm_extreme_note_text(note)) }
            .to_str()
            .unwrap_or("")
    }
    #[test]
    fn layouts() {
        assert_eq!(size_of::<RmMeasured<f64>>(), 16);
        assert_eq!(size_of::<RmMeasured<f32>>(), 8);
        assert_eq!(size_of::<RmMeasuredOut<f64>>(), 24);
        assert_eq!(size_of::<RmMeasuredOut<f32>>(), 12);
        assert_eq!(core::mem::offset_of!(RmMeasuredOut<f64>, note), 16);
        assert_eq!(core::mem::offset_of!(RmMeasuredOut<f32>, note), 8);
    }
    #[test]
    fn notes_decode() {
        assert_eq!(text(0), "no issue");
        assert_eq!(text(1), "near_limit");
        assert_eq!(text(2), "unavailable");
        assert_eq!(text(note_code(1, Some(2))), "near_limit: input 2");
        assert_eq!(text(note_code(2, Some(0))), "unavailable: input 0");
        assert_eq!(text(3), "unknown note");
        assert_eq!(text(-1), "unknown note");
    }
    #[test]
    fn bad_std_dev_leaves_output() {
        let mut out = RmMeasuredOut {
            value: 123.0_f64,
            std_dev: 123.0,
            note: 99,
        };
        for s in [-1.0, f64::INFINITY, f64::NAN] {
            let m = RmMeasured {
                value: 1.0,
                std_dev: s,
            };
            assert_eq!(check_std_dev(&m, 2).map_err(|f| f.code), Err(7 + 256 * 3));
            assert_eq!(
                out,
                RmMeasuredOut {
                    value: 123.0,
                    std_dev: 123.0,
                    note: 99
                }
            );
        }
        assert!(
            check_std_dev(
                &RmMeasured {
                    value: 1.0,
                    std_dev: 0.0_f64
                },
                0
            )
            .is_ok()
        );
        // SAFETY: out is a live exclusive output.
        unsafe { stage_out(&raw mut out, 1.0, 2.0, 257) };
        assert_eq!(out.note, 257);
        assert_eq!(kind_name(7), Some(c"invalid_std_dev"));
    }
}
