//! Edge calls of the number forms and the coverage of docs/number-forms.tsv by the C header.
use ricemath_extreme_capi::*;
use std::path::Path;

const BIG: i64 = 9_007_199_254_740_993; // 2^53 + 1: no `f64` holds it

fn one(num: i64) -> RmRatio {
    RmRatio { num, den: 1 }
}

fn kind(code: i32) -> i32 {
    code & 0xff
}

fn read(path: &str) -> String {
    // An unreadable file gives an empty text: the asserts of each test then fail.
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
        .unwrap_or_default()
}

#[test]
fn integer_above_two_pow_53_is_an_error_in_both_rounded_forms() {
    let mut out = 0.0;
    // SAFETY: valid output pointer; a null detail is allowed.
    let code = unsafe { rm_extreme_gev_pdf_i64(BIG, 0, 1, 0, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(kind(code), RM_EXTREME_INVALID_INPUT);
    assert_eq!(code >> 8, 1, "position of x");
    // SAFETY: as above.
    let code = unsafe {
        rm_extreme_gev_pdf_ratio(
            one(BIG),
            one(0),
            one(1),
            one(0),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(kind(code), RM_EXTREME_INVALID_INPUT);
    assert_eq!(code >> 8, 1, "position of x");
    // 2^53 itself is exact.
    // SAFETY: as above.
    let code =
        unsafe { rm_extreme_gev_pdf_i64(1 << 53, 0, 1, 0, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, 0);
}

#[test]
fn rounded_ratio_boundaries_preserve_fractions_and_exact_results() {
    for (x, expected) in [
        (one(-BIG), RM_EXTREME_INVALID_INPUT),
        (RmRatio { num: BIG, den: -1 }, RM_EXTREME_INVALID_INPUT),
        (RmRatio { num: BIG, den: 2 }, 0),
        (
            RmRatio {
                num: i64::MIN,
                den: -1,
            },
            0,
        ),
        (RmRatio { num: 1, den: 0 }, RM_EXTREME_INVALID_INPUT),
    ] {
        let mut out = -1.0;
        // SAFETY: valid output pointer; a null detail is allowed.
        let code = unsafe {
            rm_extreme_gev_pdf_ratio(
                x,
                one(0),
                one(1),
                one(0),
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(kind(code), expected, "{x:?}");
        if code != 0 {
            assert_eq!(code >> 8, 1, "position of x");
            assert_eq!(out, -1.0, "errors leave output untouched");
        }
    }
    let mut out = one(0);
    // SAFETY: valid output pointer; a null detail is allowed.
    let code = unsafe {
        rm_extreme_gpd_mean_ratio(
            one(BIG),
            one(1),
            one(0),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out, one(BIG + 1), "exact forms retain large integers");
}

#[test]
fn denominator_zero_is_an_error() {
    let mut out = RmRatio { num: 0, den: 1 };
    let zero = RmRatio { num: 1, den: 0 };
    // SAFETY: valid output pointer; a null detail is allowed.
    let code = unsafe {
        rm_extreme_gpd_mean_ratio(one(0), one(1), zero, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(kind(code), RM_EXTREME_INVALID_INPUT);
    assert_eq!(code >> 8, 3, "position of shape");
}

#[test]
fn exact_result_is_a_ratio() {
    let mut out = RmRatio { num: 0, den: 1 };
    // gpd_mean = loc + scale / (1 - shape) = 10 + 2 / (1 - 1/2) = 14
    // SAFETY: valid output pointer; a null detail is allowed.
    let code = unsafe {
        rm_extreme_gpd_mean_ratio(
            one(10),
            one(2),
            RmRatio { num: 1, den: 2 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out, one(14));
}

#[test]
fn exact_result_that_does_not_fit_is_an_error() {
    let mut out = one(0);
    // SAFETY: valid output pointer; a null detail is allowed.
    let code = unsafe {
        rm_extreme_gpd_mean_i64(
            i64::MAX,
            i64::MAX,
            -i64::MAX,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_ne!(code, 0);
}

#[test]
fn value_above_the_range_of_f32_is_an_error() {
    let mut out = 0.0_f32;
    // SAFETY: valid output pointer; a null detail is allowed.
    let code = unsafe {
        rm_extreme_gev_quantile_f32(
            0.5,
            f32::MAX,
            f32::MAX,
            0.0,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_ne!(code, 0);
}

#[test]
fn every_form_of_the_list_is_in_the_header_or_on_the_page() {
    let header = read("capi/include/ricemath_extreme.h");
    let page = read("docs/c-api.md");
    let section = page
        .split("## Number types")
        .nth(1)
        .expect("section Number types");
    let mut checked = 0;
    for line in read("docs/number-forms.tsv").lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let plain = format!("rm_extreme_{}(", cells[1]);
        if !header.contains(&format!(" {plain}")) {
            continue; // not bound as a scalar function: the page names these
        }
        for (column, suffix) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            let name = format!("rm_extreme_{}{suffix}", cells[1]);
            assert!(
                cells[column] == "-"
                    || header.contains(&format!(" {name}("))
                    || section.contains(&format!("`rm_extreme_{}`", cells[1])),
                "{name} is in no header and not on the page"
            );
            checked += 1;
        }
    }
    assert!(checked > 0);
}
