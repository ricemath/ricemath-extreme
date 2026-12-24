//! Native fixture call stream shared by language binding replays.
#[rustfmt::skip]
mod replay {
use std::collections::BTreeMap;
use std::io::{self, Write};
use ricemath_extreme_wasm::{call, Fault, FUNCTION_NAMES};
type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;
macro_rules! files {
    ($($name:literal),*) => { const FILES: &[(&str, &str)] = &[
        ("values", include_str!("../../tests/fixtures/values.tsv")),
        ("values_f32", include_str!("../../tests/fixtures/values_f32.tsv")),
        $(($name, include_str!(concat!("../../tests/data/", $name, ".tsv")))),*
    ]; };
}
files!("extremal_index", "extremal_index_f32", "gpd_profile", "gpd_profile_f32",
    "l_kurtosis", "l_kurtosis_f32", "likelihood_info", "likelihood_info_f32",
    "return_period", "return_period_f32", "rl_delta", "rl_delta_f32",
    "rlargest_pp", "rlargest_pp_f32", "tail_index", "tail_index_f32");
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|s| !s.is_empty() && !s.starts_with('#') && !s.starts_with("function\t"))
}
fn at<'a>(fields: &[&'a str], index: usize) -> &'a str {
    fields.get(index).copied().unwrap_or("")
}
fn num(text: &str) -> Result<f64> { Ok(text.parse()?) }
fn list(text: &str) -> Result<Vec<f64>> {
    text.split(',').filter(|s| !s.is_empty()).map(num).collect()
}
fn samples() -> Result<BTreeMap<&'static str, Vec<f64>>> {
    let mut map: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for line in lines(include_str!("../../tests/fixtures/samples.tsv")).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let values = map.entry(at(&f, 0)).or_default();
        if at(&f, 1).parse::<usize>()? != values.len() { return Err("sample index".into()); }
        values.push(num(at(&f, 2))?);
    }
    Ok(map)
}
fn data(map: &BTreeMap<&str, Vec<f64>>, name: &str, family: &str) -> Result<Vec<f64>> {
    if let Some(d) = map.get(name) { return Ok(d.clone()); }
    Ok(match (family, name) {
        (_, "empty") => vec![],
        ("gpd_profile", "nonfinite") => vec![f64::NAN; 3],
        (_, "nonfinite") => vec![f64::NAN],
        (_, "constant") => vec![1.0; 3],
        (_, "unit") => vec![1.0],
        _ => return Err(format!("unknown sample {name}").into()),
    })
}
fn bits(values: &[f64]) -> String {
    values.iter().map(|v| format!("{:016x}", v.to_bits())).collect::<Vec<_>>().join(",")
}
fn emit(out: &mut impl Write, file: &str, case: &str, name: &str, args: &[f64], error: &str) -> Result<()> {
    let function = FUNCTION_NAMES.iter().position(|n| n.to_str() == Ok(name)).ok_or("unknown function")?;
    let function = u32::try_from(function)?;
    let mut values = Vec::new();
    let result = if file.ends_with("_f32") { call::<f32>(function, args, &mut values) }
        else { call::<f64>(function, args, &mut values) };
    let (status, field, actual) = match result {
        Ok(()) => (0, String::new(), "-".to_owned()),
        Err(Fault::BadCall(reason)) => return Err(format!("{file}:{case}: BadCall: {reason}").into()),
        Err(Fault::Measured(_, _, reason)) => return Err(format!("{file}:{case}: measured fault: {reason}").into()),
        Err(Fault::Core(fault)) => {
            let detail = fault.detail();
            let field: String = detail.field.iter().take_while(|&&b| b != 0)
                .map(|b| char::from(b.to_ne_bytes()[0])).collect();
            let actual = match detail.code & 255 {
                1 => format!("InvalidInput:{field}"), 2 => "NoValue".into(),
                3 => "NoConvergence".into(), _ => "Unknown".into(),
            };
            (detail.code, field, actual)
        }
    };
    if actual != error { return Err(format!("{file}:{case}:{name}: expected {error}, got {actual}").into()); }
    writeln!(out, "R\t{}\t{function}\t{file}:{case}\t{}\t{}\t{status}\t{}",
        if file.ends_with("_f32") { "f32" } else { "f64" }, bits(args), bits(&values),
        if field.is_empty() { "-" } else { &field })?;
    Ok(())
}
fn regular(file: &str, f: &[&str], map: &BTreeMap<&str, Vec<f64>>) -> Result<(Vec<f64>, String)> {
    let family = file.trim_end_matches("_f32");
    let mut args = Vec::new();
    let mut append = |start, end| -> Result<()> {
        for value in f.iter().take(end).skip(start).filter(|v| **v != "-") { args.push(num(value)?); }
        Ok(())
    };
    let error = match family {
        "values" | "rl_delta" | "return_period" => {
            append(2, 7)?;
            if family == "rl_delta" && at(f, 7) != "-" { args.extend(list(at(f, 7))?); }
            if family == "return_period" && at(f, 8) != "-" {
                args.extend(list(at(f, 8))?); args.push(num(at(f, 7))?);
            }
            let sample = at(f, 1).split('/').next().unwrap_or("");
            if let Some(d) = map.get(sample) { args.extend(d); }
            at(f, match family { "rl_delta" => 8, "return_period" => 9, _ => 7 })
        }
        "gpd_profile" | "likelihood_info" => {
            let end = if family == "gpd_profile" { 4 } else { 5 };
            append(2, end)?; args.extend(data(map, at(f, 1), family)?); at(f, end)
        }
        "rlargest_pp" => {
            args.push(num(at(f, 2))?);
            if at(f, 0) == "point_process_log_likelihood" { args.push(num(at(f, 3))?); }
            for v in f.iter().take(7).skip(4) { args.push(num(v)?); }
            args.extend(list(at(f, 1))?); at(f, 7)
        }
        "l_kurtosis" => { args.push(num(at(f, 1))?); at(f, 2) }
        _ => return Err("unknown fixture family".into()),
    };
    Ok((args, error.to_owned()))
}
pub(super) fn run() -> Result<()> {
    let map = samples()?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    for &(file, text) in FILES {
        let family = file.trim_end_matches("_f32");
        for (row, line) in lines(text).flat_map(|l| l.split(';')).enumerate() {
            let f: Vec<_> = line.split('\t').collect();
            if matches!(family, "extremal_index" | "tail_index") {
                let extremal = family == "extremal_index";
                let start = if extremal { 3 } else { 2 };
                let width = if extremal { 7 } else { 6 };
                let mut d = if extremal { list(at(&f, 2))? } else { data(&map, at(&f, 1), family)? };
                if !extremal { d.sort_by(f64::total_cmp); }
                let tail = f.get(start..).ok_or("packed row")?;
                if tail.len() % width != 0 { return Err("packed column count".into()); }
                for (block, b) in tail.chunks(width).enumerate() {
                    let mut args = vec![num(at(b, 0))?];
                    if extremal && at(&f, 0) != "intervals_extremal_index" { args.push(num(at(b, 1))?); }
                    args.extend(&d);
                    emit(&mut out, file, &format!("{row}/{block}"), at(&f, 0), &args, at(b, if extremal { 2 } else { 1 }))?;
                    count += 1;
                }
            } else {
                let (args, error) = regular(file, &f, &map)?;
                emit(&mut out, file, &row.to_string(), at(&f, 0), &args, &error)?;
                count += 1;
            }
        }
    }
    writeln!(out, "END {count}")?;
    Ok(())
}
}
fn main() -> Result<(), Box<dyn core::error::Error>> {
    replay::run()
}
