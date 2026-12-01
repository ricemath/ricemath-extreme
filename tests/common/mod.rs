//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O and X are written in the header of each
//! fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|data, args|`: `data` is the sample of the
//! row (`tests/fixtures/samples.tsv`, empty for a function without data) and `args` is an
//! array `[T; 5]` with the numeric arguments `a1` .. `a5` of the row in the order of the
//! signature after the data (an argument that is `-` in the row is NaN; a constant index into
//! the array needs no slice check). The closure returns an [`Out`]: `Out::Value` for a number,
//! `Out::from` of a `Params` or an `LMoments`; [`replay`] takes the field that the column
//! `variant` names. Examples: `|_, a| gev_pdf(a[0], a[1], a[2], a[3]).map(Out::Value)`,
//! `|d, _| sample_l_moments(d).map(Out::from)`, `|d, a| gpd_fit_pwm(d, a[0]).map(Out::from)`.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_extreme::{Error, Float, LMoments, Params};

/// What a function under test returns: a number, fit parameters or L-moments.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Out<T> {
    /// A number.
    Value(T),
    /// Fit parameters; the row names the field `loc`, `scale` or `shape`.
    Params(Params<T>),
    /// L-moments; the row names the field `l1`, `l2`, `l3` or `t3`.
    LMoments(LMoments<T>),
}

impl<T> From<Params<T>> for Out<T> {
    fn from(p: Params<T>) -> Self {
        Self::Params(p)
    }
}

impl<T> From<LMoments<T>> for Out<T> {
    fn from(m: LMoments<T>) -> Self {
        Self::LMoments(m)
    }
}

impl<T: Float> Out<T> {
    /// The value of the field `field` (`""` for a number), or `None` when it does not fit.
    fn field(self, field: &str) -> Option<f64> {
        let v = match (self, field) {
            (Self::Value(v), "") => v,
            (Self::Params(p), "loc") => p.loc,
            (Self::Params(p), "scale") => p.scale,
            (Self::Params(p), "shape") => p.shape,
            (Self::LMoments(m), "l1") => m.l1,
            (Self::LMoments(m), "l2") => m.l2,
            (Self::LMoments(m), "l3") => m.l3,
            (Self::LMoments(m), "t3") => m.t3,
            _ => return None,
        };
        Some(v.to_f64())
    }
}

/// One fixture row.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) function: String,
    /// The column `variant`.
    pub(crate) variant: String,
    /// The sample name (`""` for a function without data).
    pub(crate) sample: String,
    /// The field of the result (`""` for a number).
    pub(crate) field: String,
    /// The numeric arguments (`a1` .. `a5` that are not `-`).
    pub(crate) args: Vec<f64>,
    /// The column `error` (`-` for a value row).
    pub(crate) error: String,
    /// The oracle value (NaN for an error row).
    pub(crate) o: f64,
    /// The scale of the bound.
    pub(crate) scale: f64,
    /// The factor `k` of the bound.
    pub(crate) k: f64,
    /// The route X value, if there is one.
    pub(crate) x: Option<f64>,
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text); NaN when the
/// text is not a number (every check with NaN fails).
fn num(field: &str) -> f64 {
    field.parse().unwrap_or(f64::NAN)
}

fn read(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_default();
    assert!(!text.is_empty(), "{}: missing or empty", path.display());
    text
}

/// The samples of `tests/fixtures/samples.tsv`, by name, in the order of their index.
pub(crate) fn samples() -> HashMap<String, Vec<f64>> {
    let mut out: HashMap<String, Vec<f64>> = HashMap::new();
    for line in read("samples.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 3, "samples.tsv: bad row {line:?}");
        let (name, value) = (f.first().copied(), f.get(2).copied());
        out.entry(name.unwrap_or_default().to_string())
            .or_default()
            .push(num(value.unwrap_or_default()));
    }
    out
}

/// Every row of `values.tsv` (f64) or `values_f32.tsv` (f32).
pub(crate) fn load<T: Float>() -> Vec<Row> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    };
    let text = read(name);
    let names = samples();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    assert_eq!(columns.len(), 13, "{name}: column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 13, "{name}: bad row {l:?}");
            let at = |i: usize| f.get(i).copied().unwrap_or("-");
            let variant = at(1).to_string();
            let (sample, field) = match variant.split_once('/') {
                Some((s, fl)) => (s.to_string(), fl.to_string()),
                None if names.contains_key(&variant) => (variant.clone(), String::new()),
                None if variant == "-" => (String::new(), String::new()),
                None => (String::new(), variant.clone()),
            };
            Row {
                function: at(0).to_string(),
                variant,
                sample,
                field,
                args: (2..7)
                    .filter(|&i| at(i) != "-")
                    .map(|i| num(at(i)))
                    .collect(),
                error: at(7).to_string(),
                o: num(at(8)),
                scale: num(at(10)),
                k: num(at(11)),
                x: (at(12) != "-").then(|| num(at(12))),
            }
        })
        .collect()
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

impl Report {
    /// `(rows, error_rows)`.
    pub(crate) fn counts(&self) -> (usize, usize) {
        (self.rows, self.error_rows)
    }
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// Checks one value row: returns the failure text, if any, and the error in units.
fn check_value<T: Float>(
    r: &Row,
    got: Result<Out<T>, Error>,
    report: &mut Report,
) -> Option<String> {
    let y = match got.map(|out| out.field(&r.field)) {
        Ok(Some(y)) => y,
        Ok(None) => return Some(format!("the result has no field {:?}", r.field)),
        Err(e) => return Some(format!("expected {:e}, got the error {e:?}", r.o)),
    };
    let unit = T::EPSILON.to_f64() * r.scale;
    let bound = r.k * unit;
    let err = (y - r.o).abs();
    if unit > 0.0 {
        report.worst = report.worst.max(err / unit);
    }
    if !within(err, bound) {
        return Some(format!(
            "route O: got {y:e}, oracle {:e}, error {err:e}, bound {bound:e}",
            r.o
        ));
    }
    if let Some(x) = r.x {
        report.x_rows += 1;
        if !within((y - x).abs(), bound + (x - r.o).abs()) {
            return Some(format!("route X: got {y:e}, scipy {x:e}"));
        }
    }
    None
}

/// Replays every row of `function` through `f(data, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
///   exactly `o`); `y` is the field of the column `variant`.
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
pub(crate) fn replay<T: Float, F: Fn(&[T], [T; 5]) -> Result<Out<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    // The field rule of a plain number (the self-check of the helper).
    assert_eq!(Out::Value(T::HALF).field(""), Some(0.5));
    assert_eq!(Out::Value(T::HALF).field("loc"), None);
    let samples = samples();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in load::<T>().iter().filter(|r| r.function == function) {
        report.rows += 1;
        let data: Vec<T> = samples
            .get(&r.sample)
            .map(|d| d.iter().map(|&v| T::from_f64(v)).collect())
            .unwrap_or_default();
        let mut args = [T::NAN; 5];
        for (slot, &v) in args.iter_mut().zip(&r.args) {
            *slot = T::from_f64(v);
        }
        let got = f(&data, args);
        let at = format!("{function} variant={} args={:?}", r.variant, r.args);
        if r.error == "-" {
            if let Some(why) = check_value(r, got, &mut report) {
                failures.push(format!("{at}: {why}"));
            }
        } else {
            report.error_rows += 1;
            if !error_ok(&r.error, &got) {
                failures.push(format!(
                    "{at}: expected {}, got {:?}",
                    r.error,
                    got.map(|_| ())
                ));
            }
        }
    }
    assert!(report.rows > 0, "no rows of {function}");
    assert!(report.x_rows <= report.rows && !report.worst.is_nan());
    assert!(
        failures.is_empty(),
        "{function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
