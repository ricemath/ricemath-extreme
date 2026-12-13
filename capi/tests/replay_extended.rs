//! C replay of the extended functions: generated rows, fixture bounds, and error parity with Rust.
#[cfg(test)]
mod tests {
    use ricemath_extreme::{Error, Float, gpd_mle, likelihood, lmoments, return_level, threshold};
    use ricemath_extreme_capi::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    // Keep CPU-bound profile replays from competing inside their timed sections.
    static REPLAY_LOCK: Mutex<()> = Mutex::new(());

    const MARKER: f64 = 123.25;

    /// One generated fixture row, in the order of the C arguments.
    #[derive(Debug, Clone)]
    struct Case {
        file: &'static str,
        function: String,
        data: Vec<f64>,
        a: [f64; 6],
        n: usize,
        cov: [[f64; 3]; 3],
        comp: Option<usize>,
        error: String,
        o: Vec<f64>,
        scale: Vec<f64>,
        k: Vec<f64>,
    }

    impl Case {
        fn new(file: &'static str, function: &str, error: &str) -> Self {
            Self {
                file,
                function: function.to_owned(),
                data: Vec::new(),
                a: [f64::NAN; 6],
                n: 0,
                cov: [[f64::NAN; 3]; 3],
                comp: None,
                error: error.to_owned(),
                o: Vec::new(),
                scale: Vec::new(),
                k: Vec::new(),
            }
        }
    }

    fn num(s: &str) -> f64 {
        s.parse().unwrap_or(f64::NAN)
    }
    fn list(s: &str) -> Vec<f64> {
        if s.is_empty() || s == "-" {
            return Vec::new();
        }
        s.split(',').map(num).collect()
    }
    fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
            .flat_map(|l| l.split(';'))
            .map(|l| l.split('\t').collect())
    }
    fn samples() -> BTreeMap<String, Vec<f64>> {
        let mut out: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for line in include_str!("../../tests/fixtures/samples.tsv").lines() {
            let f: Vec<_> = line.split('\t').collect();
            if line.starts_with('#') || f[0] == "sample" {
                continue;
            }
            out.entry(f[0].to_owned()).or_default().push(num(f[2]));
        }
        out
    }
    /// `nonfinite` is the length of the all-NaN sample, as each generator writes it.
    fn sample(samples: &BTreeMap<String, Vec<f64>>, name: &str, nonfinite: usize) -> Vec<f64> {
        match name {
            "empty" => Vec::new(),
            "unit" => vec![1.0],
            "nonfinite" => vec![f64::NAN; nonfinite],
            "constant" => vec![1.0; 3],
            _ => samples
                .get(name)
                .unwrap_or_else(|| panic!("unknown sample {name}"))
                .clone(),
        }
    }

    fn l_kurtosis(file: &'static str, text: &str) -> Vec<Case> {
        rows(text)
            .map(|f| {
                let mut c = Case::new(file, f[0], f[2]);
                c.a[0] = num(f[1]);
                (c.o, c.scale, c.k) = (list(f[3]), list(f[4]), list(f[5]));
                c
            })
            .collect()
    }
    fn likelihood_info(
        file: &'static str,
        text: &str,
        s: &BTreeMap<String, Vec<f64>>,
    ) -> Vec<Case> {
        rows(text)
            .map(|f| {
                let mut c = Case::new(file, f[0], f[5]);
                c.data = sample(s, f[1], 1);
                c.a[..3].copy_from_slice(&[num(f[2]), num(f[3]), num(f[4])]);
                (c.o, c.scale, c.k) = (list(f[6]), list(f[7]), list(f[8]));
                c
            })
            .collect()
    }
    fn gpd_profile(file: &'static str, text: &str, s: &BTreeMap<String, Vec<f64>>) -> Vec<Case> {
        rows(text)
            .map(|f| {
                let mut c = Case::new(file, f[0], f[4]);
                c.data = sample(s, f[1], 3);
                c.a[..2].copy_from_slice(&[num(f[2]), num(f[3])]);
                (c.o, c.scale, c.k) = (list(f[5]), list(f[6]), list(f[7]));
                c
            })
            .collect()
    }
    fn return_period(file: &'static str, text: &str) -> Vec<Case> {
        rows(text)
            .map(|f| {
                let mut c = Case::new(file, f[0], f[9]);
                for i in 0..5 {
                    c.a[i] = num(f[i + 2]);
                }
                c.a[5] = num(f[7]);
                let v = list(f[8]);
                for (i, row) in c.cov.iter_mut().enumerate() {
                    for (j, x) in row.iter_mut().enumerate() {
                        *x = v.get(i * 3 + j).copied().unwrap_or(f64::NAN);
                    }
                }
                if c.function.ends_with("interval") {
                    c.comp = Some(f[1].parse().unwrap_or(0));
                }
                (c.o, c.scale, c.k) = (list(f[10]), list(f[12]), list(f[13]));
                c
            })
            .collect()
    }
    fn rlargest_pp(file: &'static str, text: &str) -> Vec<Case> {
        rows(text)
            .map(|f| {
                let mut c = Case::new(file, f[0], f[7]);
                c.data = list(f[1]);
                if c.function == "gev_r_largest_log_likelihood" {
                    c.n = f[2].parse().unwrap();
                    c.a[..3].copy_from_slice(&[num(f[4]), num(f[5]), num(f[6])]);
                } else {
                    c.a[..5].copy_from_slice(&[
                        num(f[2]),
                        num(f[3]),
                        num(f[4]),
                        num(f[5]),
                        num(f[6]),
                    ]);
                }
                (c.o, c.scale, c.k) = (list(f[8]), list(f[9]), list(f[10]));
                c
            })
            .collect()
    }
    fn tail_index(file: &'static str, text: &str, s: &BTreeMap<String, Vec<f64>>) -> Vec<Case> {
        let mut out = Vec::new();
        for f in rows(text) {
            let mut data = sample(s, f[1], 3);
            data.sort_by(f64::total_cmp);
            assert_eq!((f.len() - 2) % 6, 0);
            for b in f[2..].chunks(6) {
                let mut c = Case::new(file, f[0], b[1]);
                c.data.clone_from(&data);
                c.n = b[0].parse().unwrap();
                (c.o, c.scale, c.k) = (list(b[2]), list(b[3]), list(b[4]));
                out.push(c);
            }
        }
        out
    }
    fn extremal_index(file: &'static str, text: &str) -> Vec<Case> {
        let mut out = Vec::new();
        for f in rows(text) {
            assert_eq!((f.len() - 3) % 7, 0);
            for b in f[3..].chunks(7) {
                let mut c = Case::new(file, f[0], b[2]);
                c.data = list(f[2]);
                c.a[0] = num(b[0]);
                c.n = b[1].parse().unwrap();
                (c.o, c.scale, c.k) = (list(b[3]), list(b[4]), list(b[5]));
                out.push(c);
            }
        }
        out
    }

    /// All rows of one precision: `suffix` is "" (f64) or "_f32".
    fn cases(f32_files: bool) -> Vec<Case> {
        let s = samples();
        macro_rules! pick {
            ($name:literal) => {
                if f32_files {
                    (
                        concat!($name, "_f32.tsv"),
                        include_str!(concat!("../../tests/data/", $name, "_f32.tsv")),
                    )
                } else {
                    (
                        concat!($name, ".tsv"),
                        include_str!(concat!("../../tests/data/", $name, ".tsv")),
                    )
                }
            };
        }
        let mut all = Vec::new();
        let (n, t) = pick!("l_kurtosis");
        all.extend(l_kurtosis(n, t));
        let (n, t) = pick!("likelihood_info");
        all.extend(likelihood_info(n, t, &s));
        let (n, t) = pick!("gpd_profile");
        all.extend(gpd_profile(n, t, &s));
        let (n, t) = pick!("return_period");
        all.extend(return_period(n, t));
        let (n, t) = pick!("rlargest_pp");
        all.extend(rlargest_pp(n, t));
        let (n, t) = pick!("tail_index");
        all.extend(tail_index(n, t, &s));
        let (n, t) = pick!("extremal_index");
        all.extend(extremal_index(n, t));
        all
    }

    fn blank() -> RmExtremeErrorDetail {
        RmExtremeErrorDetail {
            code: -1,
            set: 9,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn field(d: &RmExtremeErrorDetail) -> String {
        let bytes: Vec<u8> = d
            .field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8(bytes).unwrap()
    }

    /// The result of one C call: code, output values and the error detail field name.
    #[derive(Debug, PartialEq)]
    struct COut {
        code: i32,
        values: Vec<u64>,
        field: String,
    }

    fn c_call<T: Float, const N: usize>(
        f: impl FnOnce(*mut T, *mut RmExtremeErrorDetail) -> i32,
    ) -> COut {
        let mut out = [T::from_f64(MARKER); N];
        let mut detail = blank();
        let code = f(out.as_mut_ptr(), &raw mut detail);
        COut {
            code,
            values: out.iter().map(|v| v.to_f64().to_bits()).collect(),
            field: field(&detail),
        }
    }
    fn c_count(f: impl FnOnce(*mut usize, *mut RmExtremeErrorDetail) -> i32) -> COut {
        let mut out = 12_345_usize;
        let mut detail = blank();
        let code = f(&raw mut out, &raw mut detail);
        let value = if code == 0 {
            f64::from(u32::try_from(out).unwrap())
        } else {
            MARKER
        };
        assert!(code == 0 || out == 12_345, "the C call wrote out on error");
        COut {
            code,
            values: vec![value.to_bits()],
            field: field(&detail),
        }
    }
    fn wide<T: Float>(r: Result<impl IntoIterator<Item = T>, Error>) -> Result<Vec<f64>, Error> {
        r.map(|v| v.into_iter().map(Float::to_f64).collect())
    }

    macro_rules! runner {
        ($m:ident, $run:ident, $t:ty, $glk:ident $plk:ident $gs:ident $goi:ident $ps:ident $poi:ident
         $grp:ident $prp:ident $grli:ident $prli:ident $pll:ident $spi:ident $rl:ident $pp:ident
         $rcc:ident $rei:ident $iei:ident $hill:ident $mom:ident $pick:ident) => {
            mod $m {
                use super::*;
                pub(super) fn first(c: &Case) -> Option<(COut, Result<Vec<f64>, Error>)> {
                    let d: Vec<$t> = c.data.iter().map(|&v| <$t>::from_f64(v)).collect();
                    let a = c.a.map(<$t>::from_f64);
                    let cov = c.cov.map(|r| r.map(<$t>::from_f64));
                    let (dp, dl) = (d.as_ptr(), d.len());
                    let cp: *const $t = cov.as_ptr().cast();
                    match c.function.as_str() {
                        "gev_l_kurtosis" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $glk(a[0], o, e) }
                            }),
                            wide(lmoments::gev_l_kurtosis(a[0]).map(|v| [v])),
                        )),
                        "gpd_l_kurtosis" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $plk(a[0], o, e) }
                            }),
                            wide(lmoments::gpd_l_kurtosis(a[0]).map(|v| [v])),
                        )),
                        "gev_score" => Some((
                            c_call::<$t, 3>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $gs(dp, dl, a[0], a[1], a[2], o, e) }
                            }),
                            wide(likelihood::gev_score(&d, a[0], a[1], a[2])),
                        )),
                        "gev_observed_information" => Some((
                            c_call::<$t, 9>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $goi(dp, dl, a[0], a[1], a[2], o, e) }
                            }),
                            wide(
                                likelihood::gev_observed_information(&d, a[0], a[1], a[2])
                                    .map(|m| m.concat()),
                            ),
                        )),
                        "gpd_score" => Some((
                            c_call::<$t, 2>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $ps(dp, dl, a[0], a[1], a[2], o, e) }
                            }),
                            wide(likelihood::gpd_score(&d, a[0], a[1], a[2])),
                        )),
                        "gev_return_period" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $grp(a[0], a[1], a[2], a[3], o, e) }
                            }),
                            wide(
                                return_level::gev_return_period(a[0], a[1], a[2], a[3])
                                    .map(|v| [v]),
                            ),
                        )),
                        "gpd_return_period" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $prp(a[0], a[1], a[2], a[3], a[4], o, e) }
                            }),
                            wide(
                                return_level::gpd_return_period(a[0], a[1], a[2], a[3], a[4])
                                    .map(|v| [v]),
                            ),
                        )),
                        "gev_return_level_interval" => Some((
                            c_call::<$t, 2>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $grli(a[0], a[1], a[2], a[3], cp, a[5], o, e) }
                            }),
                            wide(return_level::gev_return_level_interval(
                                a[0], a[1], a[2], a[3], &cov, a[5],
                            )),
                        )),
                        "gpd_return_level_interval" => Some((
                            c_call::<$t, 2>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $prli(a[0], a[1], a[2], a[3], a[4], cp, a[5], o, e) }
                            }),
                            wide(return_level::gpd_return_level_interval(
                                a[0], a[1], a[2], a[3], a[4], &cov, a[5],
                            )),
                        )),
                        _ => None,
                    }
                }
                pub(super) fn second(c: &Case) -> Option<(COut, Result<Vec<f64>, Error>)> {
                    let d: Vec<$t> = c.data.iter().map(|&v| <$t>::from_f64(v)).collect();
                    let a = c.a.map(<$t>::from_f64);
                    let (dp, dl, n) = (d.as_ptr(), d.len(), c.n);
                    match c.function.as_str() {
                        "gpd_observed_information" => Some((
                            c_call::<$t, 4>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $poi(dp, dl, a[0], a[1], a[2], o, e) }
                            }),
                            wide(
                                likelihood::gpd_observed_information(&d, a[0], a[1], a[2])
                                    .map(|m| m.concat()),
                            ),
                        )),
                        "gpd_profile_log_likelihood" => Some((
                            c_call::<$t, 2>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $pll(dp, dl, a[0], a[1], o, e) }
                            }),
                            wide(gpd_mle::gpd_profile_log_likelihood(&d, a[0], a[1])),
                        )),
                        "gpd_shape_profile_interval" => Some((
                            c_call::<$t, 2>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $spi(dp, dl, a[0], a[1], o, e) }
                            }),
                            wide(gpd_mle::gpd_shape_profile_interval(&d, a[0], a[1])),
                        )),
                        "gev_r_largest_log_likelihood" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $rl(dp, dl, n, a[0], a[1], a[2], o, e) }
                            }),
                            wide(
                                likelihood::gev_r_largest_log_likelihood(&d, n, a[0], a[1], a[2])
                                    .map(|v| [v]),
                            ),
                        )),
                        "point_process_log_likelihood" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $pp(dp, dl, a[0], a[1], a[2], a[3], a[4], o, e) }
                            }),
                            wide(
                                likelihood::point_process_log_likelihood(
                                    &d, a[0], a[1], a[2], a[3], a[4],
                                )
                                .map(|v| [v]),
                            ),
                        )),
                        "runs_cluster_count" => Some((
                            c_count(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $rcc(dp, dl, a[0], n, o, e) }
                            }),
                            threshold::runs_cluster_count(&d, a[0], n)
                                .map(|v| vec![f64::from(u32::try_from(v).unwrap())]),
                        )),
                        "runs_extremal_index" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $rei(dp, dl, a[0], n, o, e) }
                            }),
                            wide(threshold::runs_extremal_index(&d, a[0], n).map(|v| [v])),
                        )),
                        "intervals_extremal_index" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $iei(dp, dl, a[0], o, e) }
                            }),
                            wide(threshold::intervals_extremal_index(&d, a[0]).map(|v| [v])),
                        )),
                        _ => None,
                    }
                }
                pub(super) fn third(c: &Case) -> Option<(COut, Result<Vec<f64>, Error>)> {
                    let d: Vec<$t> = c.data.iter().map(|&v| <$t>::from_f64(v)).collect();
                    let (dp, dl, n) = (d.as_ptr(), d.len(), c.n);
                    match c.function.as_str() {
                        "hill_estimator" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $hill(dp, dl, n, o, e) }
                            }),
                            wide(threshold::hill_estimator(&d, n).map(|v| [v])),
                        )),
                        "moment_estimator" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $mom(dp, dl, n, o, e) }
                            }),
                            wide(threshold::moment_estimator(&d, n).map(|v| [v])),
                        )),
                        "pickands_estimator" => Some((
                            c_call::<$t, 1>(|o, e| {
                                // SAFETY: the data, covariance, output and detail storage is live and valid for the call.
                                unsafe { $pick(dp, dl, n, o, e) }
                            }),
                            wide(threshold::pickands_estimator(&d, n).map(|v| [v])),
                        )),
                        _ => None,
                    }
                }
            }
            fn $run(c: &Case) -> (COut, Result<Vec<f64>, Error>) {
                $m::first(c)
                    .or_else(|| $m::second(c))
                    .or_else(|| $m::third(c))
                    .unwrap_or_else(|| panic!("uncovered function {}", c.function))
            }
        };
    }
    runner!(m64, run64, f64,
        rm_extreme_gev_l_kurtosis rm_extreme_gpd_l_kurtosis rm_extreme_gev_score
        rm_extreme_gev_observed_information rm_extreme_gpd_score rm_extreme_gpd_observed_information
        rm_extreme_gev_return_period rm_extreme_gpd_return_period rm_extreme_gev_return_level_interval
        rm_extreme_gpd_return_level_interval rm_extreme_gpd_profile_log_likelihood
        rm_extreme_gpd_shape_profile_interval rm_extreme_gev_r_largest_log_likelihood
        rm_extreme_point_process_log_likelihood rm_extreme_runs_cluster_count
        rm_extreme_runs_extremal_index rm_extreme_intervals_extremal_index rm_extreme_hill_estimator
        rm_extreme_moment_estimator rm_extreme_pickands_estimator);
    runner!(m32, run32, f32,
        rm_extreme_gev_l_kurtosis_f32 rm_extreme_gpd_l_kurtosis_f32 rm_extreme_gev_score_f32
        rm_extreme_gev_observed_information_f32 rm_extreme_gpd_score_f32
        rm_extreme_gpd_observed_information_f32 rm_extreme_gev_return_period_f32
        rm_extreme_gpd_return_period_f32 rm_extreme_gev_return_level_interval_f32
        rm_extreme_gpd_return_level_interval_f32 rm_extreme_gpd_profile_log_likelihood_f32
        rm_extreme_gpd_shape_profile_interval_f32 rm_extreme_gev_r_largest_log_likelihood_f32
        rm_extreme_point_process_log_likelihood_f32 rm_extreme_runs_cluster_count_f32
        rm_extreme_runs_extremal_index_f32 rm_extreme_intervals_extremal_index_f32
        rm_extreme_hill_estimator_f32 rm_extreme_moment_estimator_f32 rm_extreme_pickands_estimator_f32);

    /// The C error kind of a Rust error: the low byte of the C return code.
    fn kind(e: &Error) -> (i32, String, String) {
        match e {
            Error::InvalidInput { name, .. } => {
                (1, format!("InvalidInput:{name}"), (*name).to_owned())
            }
            Error::NoValue { .. } => (2, "NoValue".into(), String::new()),
            Error::NoConvergence { .. } => (3, "NoConvergence".into(), String::new()),
            _ => (6, "Unknown".into(), String::new()),
        }
    }

    /// Checks one row; returns a text for each difference.
    fn check(c: &Case, out: &COut, rust: &Result<Vec<f64>, Error>, eps: f64) -> Vec<String> {
        let mut bad = Vec::new();
        match rust {
            Ok(values) => {
                let bits: Vec<u64> = values.iter().map(|v| v.to_bits()).collect();
                if out.code != 0 || out.values != bits {
                    bad.push(format!("C {out:?} differs from Rust {values:?}"));
                }
                if c.error != "-" {
                    bad.push(format!("fixture error {} but Rust Ok", c.error));
                }
                let picked: Vec<f64> = match c.comp {
                    Some(i) => vec![values[i]],
                    None => values.clone(),
                };
                for (i, y) in picked.iter().enumerate() {
                    let at = |v: &Vec<f64>| v.get(i).or(v.first()).copied().unwrap_or(f64::NAN);
                    let (o, scale, k) = (at(&c.o), at(&c.scale), at(&c.k));
                    let bound = k * eps * scale;
                    let within = (y - o).abs() <= bound;
                    if !within {
                        bad.push(format!("component {i}: {y} vs {o}, bound {bound}"));
                    }
                }
            }
            Err(e) => {
                let (code, text, name) = kind(e);
                if out.code & 0xff != code || out.field != name {
                    bad.push(format!("C {out:?} differs from Rust {e:?}"));
                }
                if out.values.iter().any(|b| *b != MARKER.to_bits()) {
                    bad.push("C wrote the output on error".into());
                }
                if c.error != text {
                    bad.push(format!("fixture error {} but Rust {text}", c.error));
                }
            }
        }
        bad
    }

    /// Replays the rows that `part` selects: 0 is every function except the slow
    /// shape-profile interval, 1 and 2 are the even and odd rows of that interval.
    fn replay(f32_files: bool, part: usize) -> BTreeMap<String, (usize, usize)> {
        let mut counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut differences = Vec::new();
        let mut times: BTreeMap<String, u128> = BTreeMap::new();
        let slow = |c: &Case| c.function == "gpd_shape_profile_interval";
        let mut seen = 0;
        for c in cases(f32_files) {
            let keep = if slow(&c) {
                seen += 1;
                part == 1 + seen % 2
            } else {
                part == 0
            };
            if !keep {
                continue;
            }
            let t0 = std::time::Instant::now();
            let (out, rust, eps) = if f32_files {
                let (o, r) = run32(&c);
                (o, r, f64::from(f32::EPSILON))
            } else {
                let (o, r) = run64(&c);
                (o, r, f64::EPSILON)
            };
            for d in check(&c, &out, &rust, eps) {
                differences.push(format!("{}: {} {:?}: {d}", c.file, c.function, c.a));
            }
            *times.entry(c.function.clone()).or_default() += t0.elapsed().as_millis();
            let entry = counts.entry(c.function.clone()).or_default();
            entry.0 += 1;
            entry.1 += usize::from(c.error != "-");
        }
        println!("milliseconds per function: {times:?}");
        let count = differences.len();
        differences.truncate(20);
        assert_eq!(count, 0, "{count} differences:\n{}", differences.join("\n"));
        counts
    }

    const FUNCTIONS: [&str; 20] = [
        "gev_l_kurtosis",
        "gpd_l_kurtosis",
        "gev_score",
        "gev_observed_information",
        "gpd_score",
        "gpd_observed_information",
        "gev_return_period",
        "gpd_return_period",
        "gev_return_level_interval",
        "gpd_return_level_interval",
        "gpd_profile_log_likelihood",
        "gpd_shape_profile_interval",
        "gev_r_largest_log_likelihood",
        "point_process_log_likelihood",
        "runs_cluster_count",
        "runs_extremal_index",
        "intervals_extremal_index",
        "hill_estimator",
        "moment_estimator",
        "pickands_estimator",
    ];

    fn assert_covered(counts: &BTreeMap<String, (usize, usize)>) {
        let names: Vec<&str> = counts.keys().map(String::as_str).collect();
        let mut expected = FUNCTIONS.to_vec();
        expected.sort_unstable();
        assert_eq!(names, expected);
        for (name, (rows, errors)) in counts {
            assert!(*rows > *errors, "{name}: no value row");
        }
        assert!(counts.values().map(|c| c.1).sum::<usize>() > 0);
    }

    fn timed(f32_files: bool, part: usize) -> BTreeMap<String, (usize, usize)> {
        let _guard = REPLAY_LOCK.lock().unwrap();
        let start = std::time::Instant::now();
        let counts = replay(f32_files, part);
        println!("{counts:?}");
        assert!(start.elapsed().as_secs() < 5);
        counts
    }

    #[test]
    fn replay_f64_within_fixture_bounds_and_rust_errors() {
        let mut counts = timed(false, 0);
        counts.extend(timed(false, 1));
        assert_eq!(counts.len(), 20);
    }
    #[test]
    fn replay_f64_shape_profile_interval_odd_rows() {
        assert_eq!(timed(false, 2).len(), 1);
    }
    #[test]
    fn replay_f32_within_fixture_bounds_and_rust_errors() {
        let mut counts = timed(true, 0);
        counts.extend(timed(true, 1));
        assert_eq!(counts.len(), 20);
    }
    #[test]
    fn replay_f32_shape_profile_interval_odd_rows() {
        assert_eq!(timed(true, 2).len(), 1);
    }

    /// Every one of the 20 functions has value rows and the files have error rows.
    #[test]
    fn rows_cover_the_twenty_functions() {
        for f32_files in [false, true] {
            let mut counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
            for c in cases(f32_files) {
                let entry = counts.entry(c.function.clone()).or_default();
                entry.0 += 1;
                entry.1 += usize::from(c.error != "-");
            }
            assert_covered(&counts);
        }
    }

    /// Nonfinite and out-of-range arguments: the C kind and field equal the Rust error.
    fn edges(functions: &[&str]) {
        let _guard = REPLAY_LOCK.lock().unwrap();
        let start = std::time::Instant::now();
        let base = cases(false);
        let mut differences = Vec::new();
        let mut errors = 0;
        for &function in functions {
            let row = base
                .iter()
                .find(|c| c.function == function && c.error == "-")
                .unwrap();
            let mut edits: Vec<Case> = Vec::new();
            for i in 0..6 {
                if row.a[i].is_nan() {
                    continue;
                }
                // The shape-profile interval iterates on in-range values: nonfinite edits only, for time.
                let values: &[f64] = if function == "gpd_shape_profile_interval" {
                    &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY]
                } else {
                    &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0]
                };
                for &bad in values {
                    let mut c = row.clone();
                    c.a[i] = bad;
                    if bad.is_nan() {
                        c.error = "nan".into();
                    }
                    edits.push(c);
                }
            }
            for value in [f64::NAN, f64::INFINITY] {
                let mut c = row.clone();
                if !c.data.is_empty() {
                    c.data[0] = value;
                    if value.is_nan() {
                        c.error = "nan".into();
                    }
                    edits.push(c);
                }
            }
            // The invariant that the Go and Python binding tests check: NaN in any
            // numeric argument or data value is an InvalidInput error (C kind 1).

            for n in [0, usize::MAX] {
                let mut c = row.clone();
                c.n = n;
                edits.push(c);
            }
            let mut c = row.clone();
            c.data.clear();
            edits.push(c);
            for c in edits {
                let (out, rust) = run64(&c);
                errors += usize::from(rust.is_err());
                let invalid =
                    matches!(rust, Err(Error::InvalidInput { .. })) && out.code & 0xff == 1;
                if c.error == "nan" && !invalid {
                    differences.push(format!("{function} NaN {:?}: {out:?} {rust:?}", c.a));
                }
                let mut c = c;
                c.error = match &rust {
                    Ok(_) => "-".into(),
                    Err(e) => kind(e).1,
                };
                // Only parity is tested here: edited rows have no fixture bound.
                c.k = vec![f64::INFINITY];
                c.scale = vec![1.0];
                c.o = rust.clone().unwrap_or_default();
                for d in check(&c, &out, &rust, f64::EPSILON) {
                    if !d.starts_with("component") {
                        differences.push(format!("{function} {:?} n={}: {d}", c.a, c.n));
                    }
                }
            }
        }
        assert!(errors >= 5 * functions.len(), "{errors} error calls");
        assert!(differences.is_empty(), "{}", differences.join("\n"));
        assert!(start.elapsed().as_secs() < 5);
    }

    #[test]
    fn edge_arguments_match_rust_error_kind() {
        let fast: Vec<&str> = FUNCTIONS
            .into_iter()
            .filter(|f| *f != "gpd_shape_profile_interval")
            .collect();
        edges(&fast);
    }
    #[test]
    fn edge_arguments_match_rust_error_kind_shape_profile_interval() {
        edges(&["gpd_shape_profile_interval"]);
    }
}
