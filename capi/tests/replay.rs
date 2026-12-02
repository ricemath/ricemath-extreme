//! Bitwise C/core fixture replay, independent error codes, and concurrent calls.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_extreme::{
        Error, Float, gev, gev_mle, gpd, gpd_mle, likelihood, lmoments, moments, pwm_fit,
        return_level, sample, threshold,
    };
    use ricemath_extreme_capi::*;
    use std::collections::BTreeMap;

    const FILES: [(&str, &str); 4] = [
        (
            "values.tsv",
            include_str!("../../tests/fixtures/values.tsv"),
        ),
        (
            "values_f32.tsv",
            include_str!("../../tests/fixtures/values_f32.tsv"),
        ),
        (
            "rl_delta.tsv",
            include_str!("../../tests/data/rl_delta.tsv"),
        ),
        (
            "rl_delta_f32.tsv",
            include_str!("../../tests/data/rl_delta_f32.tsv"),
        ),
    ];
    fn lines(text: &str) -> impl Iterator<Item = &str> {
        text.lines().filter(|s| !s.starts_with('#'))
    }
    fn samples() -> BTreeMap<&'static str, Vec<f64>> {
        let mut lines = lines(include_str!("../../tests/fixtures/samples.tsv"));
        assert_eq!(lines.next(), Some("sample\tindex\tvalue"));
        let mut samples: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for line in lines {
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(), 3);
            let data = samples.entry(f[0]).or_default();
            assert_eq!(f[1].parse::<usize>().unwrap(), data.len());
            data.push(f[2].parse::<f64>().unwrap());
        }
        let expected = [
            ("flat", 3),
            ("gev_a", 60),
            ("gev_b", 200),
            ("gev_c", 40),
            ("gev_d", 25),
            ("gev_far", 50),
            ("gpd_a", 80),
            ("gpd_b", 150),
            ("gpd_c", 50),
            ("gpd_d", 30),
            ("nan", 3),
            ("short", 2),
            ("unsorted", 5),
        ];
        for (name, count) in expected {
            assert_eq!(samples[name].len(), count);
        }
        assert_eq!(expected.iter().map(|(_, n)| n).sum::<usize>(), 698);
        samples
    }
    #[derive(Debug)]
    struct Row {
        function: &'static str,
        args: [f64; 5],
        data: Vec<f64>,
        cov: [[f64; 3]; 3],
        error: &'static str,
    }
    fn read(text: &'static str) -> Vec<Row> {
        let samples = samples();
        let mut lines = lines(text);
        let header = lines.next().unwrap();
        let delta = header.starts_with("function\tcomp\t");
        assert_eq!(
            header,
            if delta {
                "function\tcomp\ta1\ta2\ta3\ta4\ta5\tcov\terror\to\to_dec\tscale\tk\tx"
            } else {
                "function\tvariant\ta1\ta2\ta3\ta4\ta5\terror\to\to_dec\tscale\tk\tx"
            }
        );
        lines
            .filter_map(|line| {
                let f: Vec<_> = line.split('\t').collect();
                if !COUNTS.iter().any(|(name, _, _)| *name == f[0]) {
                    return None;
                }
                assert_eq!(f.len(), if delta { 14 } else { 13 });
                let mut args = [f64::NAN; 5];
                for (slot, value) in args.iter_mut().zip(f[2..7].iter().filter(|v| **v != "-")) {
                    *slot = value.parse::<f64>().unwrap();
                }
                let mut cov = [[0.0; 3]; 3];
                if delta && f[7] != "-" {
                    let c: Vec<_> = f[7].split(',').map(|v| v.parse::<f64>().unwrap()).collect();
                    assert_eq!(c.len(), 9);
                    cov = [[c[0], c[1], c[2]], [c[3], c[4], c[5]], [c[6], c[7], c[8]]];
                }
                let sample = f[1].split('/').next().unwrap();
                Some(Row {
                    function: f[0],
                    args,
                    data: samples.get(sample).cloned().unwrap_or_default(),
                    cov,
                    error: f[if delta { 8 } else { 7 }],
                })
            })
            .collect()
    }
    // Independent C argument positions, including the sample-length slot.
    fn names(function: &str) -> &'static [&'static str] {
        match function {
            "gev_pdf" | "gev_ln_pdf" | "gev_cdf" | "gev_sf" | "gpd_pdf" | "gpd_ln_pdf"
            | "gpd_cdf" | "gpd_sf" => &["x", "loc", "scale", "shape", "out"],
            "gev_quantile" | "gpd_quantile" => &["p", "loc", "scale", "shape", "out"],
            "gev_mean" | "gev_variance" | "gpd_mean" | "gpd_variance" | "gev_l_moments"
            | "gpd_l_moments" => &["loc", "scale", "shape", "out"],
            "sample_l_moments" | "gev_fit_pwm" | "gev_fit_mle" => &["data", "data_len", "out"],
            "gpd_fit_pwm" | "gpd_fit_mle" | "mean_excess" => {
                &["data", "data_len", "threshold", "out"]
            }
            "gev_log_likelihood" => &["data", "data_len", "loc", "scale", "shape", "out"],
            "gpd_log_likelihood" => &["data", "data_len", "threshold", "scale", "shape", "out"],
            "gev_return_level" => &["period", "loc", "scale", "shape", "out"],
            "gpd_return_level" => &["period", "rate", "threshold", "scale", "shape", "out"],
            "gpd_mean_excess" => &["level", "threshold", "scale", "shape", "out"],
            "gev_return_level_gradient" => &[
                "period",
                "loc",
                "scale",
                "shape",
                "out_loc",
                "out_scale",
                "out_shape",
            ],
            "gpd_return_level_gradient" => &[
                "period",
                "rate",
                "threshold",
                "scale",
                "shape",
                "out_rate",
                "out_scale",
                "out_shape",
            ],
            "gev_return_level_variance" => &["period", "loc", "scale", "shape", "cov", "out"],
            "gpd_return_level_variance" => &[
                "period",
                "rate",
                "threshold",
                "scale",
                "shape",
                "cov",
                "out",
            ],
            _ => panic!("unknown function {function}"),
        }
    }
    fn expected_error(e: &Error, function: &str) -> (i32, String) {
        match e {
            Error::InvalidInput { name, .. } => {
                let position = names(function)
                    .iter()
                    .position(|n| n == name)
                    .expect("error name absent from explicit table");
                (
                    1 + 256 * (i32::try_from(position).unwrap() + 1),
                    format!("InvalidInput:{name}"),
                )
            }
            Error::NoValue { .. } => (2, "NoValue".into()),
            Error::NoConvergence { .. } => (3, "NoConvergence".into()),
            _ => (6, "Unknown".into()),
        }
    }
    trait Scalar: Float {
        fn bits(self) -> u64;
    }
    impl Scalar for f64 {
        fn bits(self) -> u64 {
            self.to_bits()
        }
    }
    impl Scalar for f32 {
        fn bits(self) -> u64 {
            u64::from(self.to_bits())
        }
    }
    trait Output: Copy {
        fn marker() -> Self;
        fn bits(self) -> Vec<u64>;
    }
    macro_rules! scalar_output {
        ($t:ty) => {
            impl Output for $t {
                fn marker() -> Self {
                    123.25
                }
                fn bits(self) -> Vec<u64> {
                    vec![Scalar::bits(self)]
                }
            }
        };
    }
    scalar_output!(f64);
    scalar_output!(f32);
    macro_rules! struct_output {
        ($s:ident, $($field:ident),+) => { impl<T: Scalar> Output for $s<T> {
            fn marker() -> Self { Self { $($field:T::from_f64(123.25)),+ } }
            fn bits(self) -> Vec<u64> { vec![$(self.$field.bits()),+] }
        } };
    }
    struct_output!(RmExtremeParams, loc, scale, shape);
    struct_output!(RmExtremeLMoments, l1, l2, l3, t3);
    impl<T: Scalar> Output for [T; 3] {
        fn marker() -> Self {
            [T::from_f64(123.25); 3]
        }
        fn bits(self) -> Vec<u64> {
            self.map(Scalar::bits).to_vec()
        }
    }
    fn detail(value: i32) -> RmExtremeErrorDetail {
        RmExtremeErrorDetail {
            code: value,
            set: value.unsigned_abs(),
            expected: 7,
            found: 8,
            index: 9,
            expected_value: 10.0,
            found_value: 11.0,
            field: [1; 32],
            reason: [2; 128],
        }
    }
    fn zero_detail() -> RmExtremeErrorDetail {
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
    #[derive(Clone, Debug, PartialEq)]
    struct Outcome {
        code: i32,
        bits: Vec<u64>,
        detail: RmExtremeErrorDetail,
    }
    fn call<O: Output>(
        mut invoke: impl FnMut(&mut O, *mut RmExtremeErrorDetail) -> i32,
        null: bool,
    ) -> Outcome {
        let mut output = O::marker();
        let mut detail = detail(-77);
        let code = invoke(
            &mut output,
            if null {
                ptr::null_mut()
            } else {
                &raw mut detail
            },
        );
        Outcome {
            code,
            bits: output.bits(),
            detail,
        }
    }
    fn compare<O: Output>(
        row: &Row,
        result: Result<O, Error>,
        actual: &Outcome,
        null: &Outcome,
    ) -> bool {
        let (code, bits, detail, error) = match result {
            Ok(value) => (0, value.bits(), zero_detail(), "-".into()),
            Err(e) => {
                let (code, error) = expected_error(&e, row.function);
                (
                    code,
                    O::marker().bits(),
                    fault_of(&e, names(row.function)).detail(),
                    error,
                )
            }
        };
        actual
            == &Outcome {
                code,
                bits: bits.clone(),
                detail,
            }
            && actual.detail.code == code
            && row.error == error
            && (code == 0 || (null.code == code && null.bits == bits))
    }
    macro_rules! convert {
        (scalar, $v:expr) => {
            $v
        };
        (gradient, $v:expr) => {
            $v
        };
        (params, $v:expr) => {
            $v.map(|p| params_of(&p))
        };
        (lmom, $v:expr) => {
            $v.map(|p| l_moments_of(&p))
        };
    }
    macro_rules! core_call {
        (numbers, $r:path, $d:ident, $c:ident, $($a:expr),*) => { $r($($a),*) };
        (data, $r:path, $d:ident, $c:ident, $($a:expr),*) => { $r(&$d $(,$a)*) };
        (gradient, $r:path, $d:ident, $c:ident, $($a:expr),*) => { $r($($a),*) };
        (variance, $r:path, $d:ident, $c:ident, $($a:expr),*) => { $r($($a,)* &$c) };
    }
    macro_rules! c_call {
        (numbers, $f:ident, $d:ident, $c:ident, $o:ident, $e:ident, $($a:expr),*) => { $f($($a,)* $o,$e) };
        (data, $f:ident, $d:ident, $c:ident, $o:ident, $e:ident, $($a:expr),*) => { $f($d.as_ptr(),$d.len(),$($a,)* $o,$e) };
        (gradient, $f:ident, $d:ident, $c:ident, $o:ident, $e:ident, $($a:expr),*) => { $f($($a,)* &raw mut $o[0],&raw mut $o[1],&raw mut $o[2],$e) };
        (variance, $f:ident, $d:ident, $c:ident, $o:ident, $e:ident, $($a:expr),*) => { $f($($a,)* $c.as_ptr().cast(),$o,$e) };
    }
    macro_rules! calls {
        ($($kind:ident $out:ident $module:ident::$r:ident $f:ident $f32:ident [$($i:literal),*];)*) => {
            calls!(@one run64 f64; $($kind $out $module::$r $f [$($i),*];)*);
            calls!(@one run32 f32; $($kind $out $module::$r $f32 [$($i),*];)*);
        };
        (@one $run:ident $t:ty; $($kind:ident $out:ident $module:ident::$r:ident $f:ident [$($i:literal),*];)*) => {
            fn $run(row: &Row, check: bool) -> (Outcome,bool) {
                let a = row.args.map(<$t>::from_f64);
                let d: Vec<$t> = row.data.iter().copied().map(<$t>::from_f64).collect();
                let c = row.cov.map(|r| r.map(<$t>::from_f64));
                match row.function {
                    $(stringify!($r) => {
                        let invoke = |o: &mut _, e| {
                            // SAFETY: all storage is live, aligned, distinct and valid for the call.
                            unsafe { c_call!($kind,$f,d,c,o,e,$(a[$i]),*) }
                        };
                        let actual = call(invoke,false);
                        let ok = !check || {
                            let result = convert!($out, core_call!($kind,$module::$r,d,c,$(a[$i]),*));
                            let null = if result.is_err() {call(invoke,true)} else {actual.clone()};
                            compare(row,result,&actual,&null)
                        };
                        (actual,ok)
                    },)*
                    _ => panic!("uncovered function {}",row.function),
                }
            }
        };
    }
    calls! {
        numbers scalar gev::gev_pdf rm_extreme_gev_pdf rm_extreme_gev_pdf_f32 [0,1,2,3];
        numbers scalar gev::gev_ln_pdf rm_extreme_gev_ln_pdf rm_extreme_gev_ln_pdf_f32 [0,1,2,3];
        numbers scalar gev::gev_cdf rm_extreme_gev_cdf rm_extreme_gev_cdf_f32 [0,1,2,3];
        numbers scalar gev::gev_sf rm_extreme_gev_sf rm_extreme_gev_sf_f32 [0,1,2,3];
        numbers scalar gev::gev_quantile rm_extreme_gev_quantile rm_extreme_gev_quantile_f32 [0,1,2,3];
        numbers scalar gpd::gpd_pdf rm_extreme_gpd_pdf rm_extreme_gpd_pdf_f32 [0,1,2,3];
        numbers scalar gpd::gpd_ln_pdf rm_extreme_gpd_ln_pdf rm_extreme_gpd_ln_pdf_f32 [0,1,2,3];
        numbers scalar gpd::gpd_cdf rm_extreme_gpd_cdf rm_extreme_gpd_cdf_f32 [0,1,2,3];
        numbers scalar gpd::gpd_sf rm_extreme_gpd_sf rm_extreme_gpd_sf_f32 [0,1,2,3];
        numbers scalar gpd::gpd_quantile rm_extreme_gpd_quantile rm_extreme_gpd_quantile_f32 [0,1,2,3];
        numbers scalar moments::gev_mean rm_extreme_gev_mean rm_extreme_gev_mean_f32 [0,1,2];
        numbers scalar moments::gev_variance rm_extreme_gev_variance rm_extreme_gev_variance_f32 [0,1,2];
        numbers scalar moments::gpd_mean rm_extreme_gpd_mean rm_extreme_gpd_mean_f32 [0,1,2];
        numbers scalar moments::gpd_variance rm_extreme_gpd_variance rm_extreme_gpd_variance_f32 [0,1,2];
        numbers lmom lmoments::gev_l_moments rm_extreme_gev_l_moments rm_extreme_gev_l_moments_f32 [0,1,2];
        numbers lmom lmoments::gpd_l_moments rm_extreme_gpd_l_moments rm_extreme_gpd_l_moments_f32 [0,1,2];
        data lmom sample::sample_l_moments rm_extreme_sample_l_moments rm_extreme_sample_l_moments_f32 [];
        data params pwm_fit::gev_fit_pwm rm_extreme_gev_fit_pwm rm_extreme_gev_fit_pwm_f32 [];
        data params pwm_fit::gpd_fit_pwm rm_extreme_gpd_fit_pwm rm_extreme_gpd_fit_pwm_f32 [0];
        data params gev_mle::gev_fit_mle rm_extreme_gev_fit_mle rm_extreme_gev_fit_mle_f32 [];
        data params gpd_mle::gpd_fit_mle rm_extreme_gpd_fit_mle rm_extreme_gpd_fit_mle_f32 [0];
        data scalar likelihood::gev_log_likelihood rm_extreme_gev_log_likelihood rm_extreme_gev_log_likelihood_f32 [0,1,2];
        data scalar likelihood::gpd_log_likelihood rm_extreme_gpd_log_likelihood rm_extreme_gpd_log_likelihood_f32 [0,1,2];
        data scalar threshold::mean_excess rm_extreme_mean_excess rm_extreme_mean_excess_f32 [0];
        numbers scalar return_level::gev_return_level rm_extreme_gev_return_level rm_extreme_gev_return_level_f32 [0,1,2,3];
        numbers scalar return_level::gpd_return_level rm_extreme_gpd_return_level rm_extreme_gpd_return_level_f32 [0,1,2,3,4];
        numbers scalar threshold::gpd_mean_excess rm_extreme_gpd_mean_excess rm_extreme_gpd_mean_excess_f32 [0,1,2,3];
        gradient gradient return_level::gev_return_level_gradient rm_extreme_gev_return_level_gradient rm_extreme_gev_return_level_gradient_f32 [0,1,2,3];
        variance scalar return_level::gev_return_level_variance rm_extreme_gev_return_level_variance rm_extreme_gev_return_level_variance_f32 [0,1,2,3];
        gradient gradient return_level::gpd_return_level_gradient rm_extreme_gpd_return_level_gradient rm_extreme_gpd_return_level_gradient_f32 [0,1,2,3,4];
        variance scalar return_level::gpd_return_level_variance rm_extreme_gpd_return_level_variance rm_extreme_gpd_return_level_variance_f32 [0,1,2,3,4];
    }
    const COUNTS: [(&str, (usize, usize), (usize, usize)); 31] = [
        ("gev_pdf", (443, 14), (429, 14)),
        ("gev_ln_pdf", (452, 104), (452, 113)),
        ("gev_cdf", (443, 14), (445, 14)),
        ("gev_sf", (452, 14), (435, 14)),
        ("gev_quantile", (484, 58), (484, 121)),
        ("gpd_pdf", (452, 14), (435, 14)),
        ("gpd_ln_pdf", (467, 128), (467, 132)),
        ("gpd_cdf", (467, 14), (467, 14)),
        ("gpd_sf", (452, 14), (435, 14)),
        ("gpd_quantile", (484, 37), (484, 79)),
        ("gev_mean", (86, 14), (86, 14)),
        ("gev_variance", (86, 23), (86, 23)),
        ("gpd_mean", (86, 14), (86, 14)),
        ("gpd_variance", (86, 23), (86, 23)),
        ("gev_l_moments", (344, 56), (344, 56)),
        ("gpd_l_moments", (344, 56), (344, 56)),
        ("sample_l_moments", (52, 16), (52, 16)),
        ("gev_fit_pwm", (27, 12), (27, 12)),
        ("gpd_fit_pwm", (30, 18), (30, 18)),
        ("gev_fit_mle", (24, 9), (24, 9)),
        ("gpd_fit_mle", (27, 18), (27, 18)),
        ("gev_log_likelihood", (25, 6), (25, 6)),
        ("gpd_log_likelihood", (21, 5), (21, 5)),
        ("mean_excess", (39, 12), (39, 12)),
        ("gev_return_level", (280, 7), (280, 7)),
        ("gpd_return_level", (598, 208), (598, 208)),
        ("gpd_mean_excess", (82, 16), (82, 16)),
        ("gev_return_level_gradient", (49, 9), (49, 9)),
        ("gev_return_level_variance", (52, 12), (52, 12)),
        ("gpd_return_level_gradient", (51, 11), (51, 11)),
        ("gpd_return_level_variance", (54, 14), (54, 14)),
    ];
    #[test]
    fn replay() {
        let mut differences = Vec::new();
        for (index, (file, text)) in FILES.into_iter().enumerate() {
            let mut counts = BTreeMap::new();
            for row in read(text) {
                let (_, ok) = if index % 2 == 0 {
                    run64(&row, true)
                } else {
                    run32(&row, true)
                };
                if !ok {
                    differences.push(format!(
                        "{file}: {} args={:?} data={:?} cov={:?}",
                        row.function, row.args, row.data, row.cov
                    ));
                }
                let count = counts.entry(row.function).or_insert((0, 0));
                count.0 += 1;
                count.1 += usize::from(row.error != "-");
            }
            for (function, n64, n32) in COUNTS {
                if function.ends_with("gradient") || function.ends_with("_level_variance") {
                    if index < 2 {
                        continue;
                    }
                } else if index >= 2 {
                    continue;
                }
                assert_eq!(
                    counts.get(function),
                    Some(&if index % 2 == 0 { n64 } else { n32 }),
                    "{file}: {function}"
                );
            }
            let sum = counts
                .values()
                .fold((0, 0), |(n, e), (a, b)| (n + a, e + b));
            assert_eq!(
                sum,
                [(6833, 924), (6770, 1042), (206, 46), (206, 46)][index]
            );
            println!("{file}: {} rows ({} error rows)", sum.0, sum.1);
        }
        assert!(
            differences.is_empty(),
            "{} differences:\n{}",
            differences.len(),
            differences
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    #[test]
    fn threads() {
        let rows: Vec<_> = read(FILES[0].1)
            .into_iter()
            .filter(|r| matches!(r.function, "gev_quantile" | "gpd_fit_pwm" | "mean_excess"))
            .chain(
                read(FILES[2].1)
                    .into_iter()
                    .filter(|r| r.function == "gpd_return_level_variance"),
            )
            .collect();
        let expected: Vec<_> = rows.iter().map(|r| run64(r, false).0).collect();
        std::thread::scope(|scope| {
            for start in 0..4 {
                let (rows, expected) = (&rows, &expected);
                scope.spawn(move || {
                    for _ in 0..3 {
                        for offset in 0..rows.len() {
                            let i = (start + offset) % rows.len();
                            assert_eq!(
                                run64(&rows[i], false).0,
                                expected[i],
                                "{} row {i}",
                                rows[i].function
                            );
                        }
                    }
                });
            }
        });
    }
}
