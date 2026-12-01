//! Writes the validation report: for every function and float type, the measured agreement
//! with the fixtures of `tests/fixtures/`.
//!
//! `cargo run --offline --example validation_report [-- <output file>]`; the default output is
//! `docs/validation-report.json`. The format of the fixtures is in their header. `worst` is the
//! largest error against route O in units of `eps * scale` of its row (the bound is `k`); it
//! is `1e999` when a value row gives no value, or misses a value that must be exact.

use ricemath_extreme::{self as ex, Error, Float, LMoments, Params};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::{env, fs, io};

/// The result of a function: a number or named fields.
enum Out<T> {
    Value(T),
    Params(Params<T>),
    LMoments(LMoments<T>),
}

impl<T: Float> Out<T> {
    fn field(&self, name: &str) -> Option<f64> {
        let v = match (self, name) {
            (Self::Value(v), "") => *v,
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

fn call<T: Float>(function: &str, d: &[T], args: [T; 5]) -> io::Result<Result<Out<T>, Error>> {
    let [a, b, c, e, f] = args;
    let value = Out::Value;
    let params = Out::Params;
    let moments = Out::LMoments;
    Ok(match function {
        "gev_pdf" => ex::gev_pdf(a, b, c, e).map(value),
        "gev_ln_pdf" => ex::gev_ln_pdf(a, b, c, e).map(value),
        "gev_cdf" => ex::gev_cdf(a, b, c, e).map(value),
        "gev_sf" => ex::gev_sf(a, b, c, e).map(value),
        "gev_quantile" => ex::gev_quantile(a, b, c, e).map(value),
        "gpd_pdf" => ex::gpd_pdf(a, b, c, e).map(value),
        "gpd_ln_pdf" => ex::gpd_ln_pdf(a, b, c, e).map(value),
        "gpd_cdf" => ex::gpd_cdf(a, b, c, e).map(value),
        "gpd_sf" => ex::gpd_sf(a, b, c, e).map(value),
        "gpd_quantile" => ex::gpd_quantile(a, b, c, e).map(value),
        "gev_mean" => ex::gev_mean(a, b, c).map(value),
        "gev_variance" => ex::gev_variance(a, b, c).map(value),
        "gpd_mean" => ex::gpd_mean(a, b, c).map(value),
        "gpd_variance" => ex::gpd_variance(a, b, c).map(value),
        "gev_return_level" => ex::gev_return_level(a, b, c, e).map(value),
        "gpd_return_level" => ex::gpd_return_level(a, b, c, e, f).map(value),
        "gev_l_moments" => ex::gev_l_moments(a, b, c).map(moments),
        "gpd_l_moments" => ex::gpd_l_moments(a, b, c).map(moments),
        "sample_l_moments" => ex::sample_l_moments(d).map(moments),
        "gev_fit_pwm" => ex::gev_fit_pwm(d).map(params),
        "gpd_fit_pwm" => ex::gpd_fit_pwm(d, a).map(params),
        "gev_fit_mle" => ex::gev_fit_mle(d).map(params),
        "gpd_fit_mle" => ex::gpd_fit_mle(d, a).map(params),
        "gev_log_likelihood" => ex::gev_log_likelihood(d, a, b, c).map(value),
        "gpd_log_likelihood" => ex::gpd_log_likelihood(d, a, b, c).map(value),
        "mean_excess" => ex::mean_excess(d, a).map(value),
        "gpd_mean_excess" => ex::gpd_mean_excess(a, b, c, e).map(value),
        _ => return Err(bad(function)),
    })
}

/// The counts of one function and type.
#[derive(Default)]
struct Entry {
    value_rows: usize,
    error_rows: usize,
    error_rows_ok: usize,
    x_rows: usize,
    worst: f64,
    k: f64,
}

impl Entry {
    fn json(&self) -> String {
        let worst = if self.worst.is_finite() {
            format!("{:.2e}", self.worst)
        } else {
            "1e999".to_string()
        };
        format!(
            "{{\"error_rows\": {}, \"error_rows_ok\": {}, \"k\": {:.2e}, \"value_rows\": {}, \
             \"worst\": {worst}, \"x_rows\": {}}}",
            self.error_rows, self.error_rows_ok, self.k, self.value_rows, self.x_rows
        )
    }
}

type Report = BTreeMap<String, BTreeMap<&'static str, Entry>>;

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("bad fixture: {what}"))
}

fn number(text: &str) -> io::Result<f64> {
    text.parse().map_err(|_| bad(text))
}

/// The rows of a fixture file, without the comments and the line of column names.
fn rows(name: &str) -> io::Result<Vec<Vec<String>>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    Ok(fs::read_to_string(path)?
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect())
}

fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => want == "NoValue" && matches!(got, Err(Error::NoValue { .. })),
    }
}

fn measure<T: Float>(
    kind: &'static str,
    file: &str,
    samples: &HashMap<String, Vec<f64>>,
    report: &mut Report,
) -> io::Result<()> {
    for row in rows(file)? {
        let [
            function,
            variant,
            a1,
            a2,
            a3,
            a4,
            a5,
            error,
            o,
            _,
            scale,
            k,
            x,
        ] = row.as_slice()
        else {
            return Err(bad(&row.join(" ")));
        };
        // The variant is `-`, a field, a sample name or `sample/field`.
        let (sample, field) = match variant.split_once('/') {
            Some(pair) => pair,
            None if samples.contains_key(variant) => (variant.as_str(), ""),
            None if variant == "-" => ("", ""),
            None => ("", variant.as_str()),
        };
        let data: Vec<T> = samples
            .get(sample)
            .map(|d| d.iter().map(|&v| T::from_f64(v)).collect())
            .unwrap_or_default();
        let mut args = [T::NAN; 5];
        for (slot, text) in args.iter_mut().zip([a1, a2, a3, a4, a5]) {
            if text != "-" {
                *slot = T::from_f64(number(text)?);
            }
        }
        let got = call(function, &data, args)?;
        let entry = report
            .entry(function.clone())
            .or_default()
            .entry(kind)
            .or_default();
        entry.k = entry.k.max(number(k)?);
        if error != "-" {
            entry.error_rows += 1;
            entry.error_rows_ok += usize::from(error_ok(error, &got));
            continue;
        }
        entry.value_rows += 1;
        entry.x_rows += usize::from(x != "-");
        let unit = T::EPSILON.to_f64() * number(scale)?;
        let err = match got.ok().and_then(|out| out.field(field)) {
            Some(y) => (y - number(o)?).abs(),
            None => f64::INFINITY,
        };
        // `f64::max` would drop a NaN: a NaN result counts as infinite.
        let units = match err / unit {
            _ if err <= 0.0 => 0.0,
            u if u.is_nan() => f64::INFINITY,
            u => u,
        };
        entry.worst = entry.worst.max(units);
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let output = env::args_os().nth(1).map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json"),
        Into::into,
    );
    let mut samples: HashMap<String, Vec<f64>> = HashMap::new();
    for row in rows("samples.tsv")? {
        let [name, _, value] = row.as_slice() else {
            return Err(bad(&row.join(" ")));
        };
        samples
            .entry(name.clone())
            .or_default()
            .push(number(value)?);
    }
    let mut report = Report::new();
    measure::<f64>("f64", "values.tsv", &samples, &mut report)?;
    measure::<f32>("f32", "values_f32.tsv", &samples, &mut report)?;
    let functions: Vec<String> = report
        .iter()
        .map(|(function, kinds)| {
            let lines: Vec<String> = kinds
                .iter()
                .map(|(kind, entry)| format!("    \"{kind}\": {}", entry.json()))
                .collect();
            format!("  \"{function}\": {{\n{}\n  }}", lines.join(",\n"))
        })
        .collect();
    fs::write(output, format!("{{\n{}\n}}\n", functions.join(",\n")))
}
