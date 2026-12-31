//! Pin plain calls without changing their evaluation or the independent accuracy tests.
//!
//! Regenerate deliberately (from the repository root, with pipefail enabled):
//! `cargo test --offline --locked -j 2 --test plain_api_unchanged emit_plain_api -- --ignored --nocapture | python3 -I tools/oracle/gen_plain_api.py`.
//! The generator captures the ignored emitter; tests only read the baseline.

use core::fmt::Write as _;
use ricemath_extreme::Float;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

type Check = Result<(), Box<dyn core::error::Error>>;

fn compact(text: &str) -> String {
    text.split_whitespace().collect()
}

fn rust_signatures(
    path: &Path,
    out: &mut BTreeMap<String, String>,
    generated: &BTreeSet<String>,
) -> Check {
    for entry in fs::read_dir(path)? {
        let path = entry?.path();
        // Generated forms are additions; the handwritten API remains pinned.
        if path.ends_with("generated") {
            continue;
        }
        if path.is_dir() {
            rust_signatures(&path, out, generated)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(&path)?;
            let module = path
                .strip_prefix(Path::new(env!("CARGO_MANIFEST_DIR")))?
                .to_string_lossy()
                .replace('\\', "/");
            for part in source.split("\npub fn ").skip(1) {
                let signature = part.split_once('{').ok_or("function without body")?.0;
                let name = signature.split(['<', '(']).next().ok_or("missing name")?;
                out.insert(format!("rust:{module}:{name}"), compact(signature));
            }
            if path.ends_with("float.rs") {
                let body = source
                    .split_once("pub trait Float:")
                    .ok_or("Float missing")?
                    .1;
                let body = body.split_once("\n}").ok_or("Float end missing")?.0;
                for part in body.split("\n    fn ").skip(1) {
                    let signature = part.split_once(';').ok_or("method end missing")?.0;
                    let name = signature.split('(').next().ok_or("method name missing")?;
                    out.insert(format!("trait:Float:{name}"), compact(signature));
                }
            }
            exports(&module, &source, out, generated)?;
        }
    }
    Ok(())
}

fn exports(
    module: &str,
    source: &str,
    out: &mut BTreeMap<String, String>,
    generated: &BTreeSet<String>,
) -> Check {
    for part in source.split("\npub use ").skip(1) {
        let declaration = compact(part.split_once(';').ok_or("export end missing")?.0);
        if declaration == "forms::*" && source.contains("#[path = \"generated/") {
            continue;
        }
        if let Some((prefix, names)) = declaration.split_once("::{") {
            for name in names
                .trim_end_matches('}')
                .split(',')
                .filter(|name| !name.is_empty() && !generated.contains(*name))
            {
                out.insert(
                    format!("export:{module}:{name}"),
                    format!("{prefix}::{name}"),
                );
            }
        } else {
            let name = declaration
                .rsplit("::")
                .next()
                .ok_or("export name missing")?;
            out.insert(format!("export:{module}:{name}"), declaration.clone());
        }
    }
    Ok(())
}

fn signatures() -> Result<BTreeMap<String, String>, Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = BTreeMap::new();
    let generated = fs::read_dir(root.join("src/generated"))?
        .map(|entry| fs::read_to_string(entry?.path()))
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .flat_map(|text| {
            text.lines().filter_map(|line| {
                line.strip_prefix("pub fn ")?
                    .split('(')
                    .next()
                    .map(str::to_owned)
            })
        })
        .collect();
    rust_signatures(&root.join("src"), &mut out, &generated)?;
    let header = fs::read_to_string(root.join("capi/include/ricemath_extreme.h"))?;
    for line in header
        .lines()
        .filter(|line| line.contains("rm_extreme_") && line.ends_with(");"))
    {
        let name = line.split_once("rm_extreme_").ok_or("C name missing")?.1;
        let name = name.split('(').next().ok_or("C function missing")?;
        out.insert(format!("c:rm_extreme_{name}"), compact(line));
    }
    Ok(out)
}

trait PinFloat: Float {
    fn bits(self) -> u64;
}

impl PinFloat for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}

impl PinFloat for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

macro_rules! pin {
    ($out:expr, $width:expr, $name:ident, $point:expr, $value:expr) => {{
        let values = $value?;
        let mut bits = String::new();
        for value in values {
            write!(bits, "{:016x},", value.bits())?;
        }
        $out.insert(
            format!("bits:{}:{}:{}", stringify!($name), $width, $point),
            bits,
        );
    }};
}
macro_rules! one {
        ($out:expr, $width:expr, $module:ident, $name:ident, $point:expr, $($arg:expr),+) => {
            pin!($out, $width, $name, $point, ricemath_extreme::$module::$name($($arg),+).map(|v| vec![v]));
        };
    }
fn distribution_values<T: PinFloat>(width: &str, out: &mut BTreeMap<String, String>) -> Check {
    for (point, shape) in [-0.2, 0.0, 0.2].into_iter().enumerate() {
        let [x, loc, scale, shape, p, _period, _rate] = [
            3.0,
            1.0,
            2.0,
            shape,
            0.25 + f64::from(u32::try_from(point)?) * 0.25,
            10.0 + f64::from(u32::try_from(point)?) * 20.0,
            0.5,
        ]
        .map(T::from_f64);
        one!(out, width, gev, gev_pdf, point, x, loc, scale, shape);
        one!(out, width, gev, gev_ln_pdf, point, x, loc, scale, shape);
        one!(out, width, gev, gev_cdf, point, x, loc, scale, shape);
        one!(out, width, gev, gev_sf, point, x, loc, scale, shape);
        one!(out, width, gev, gev_quantile, point, p, loc, scale, shape);
        one!(out, width, gpd, gpd_pdf, point, x, loc, scale, shape);
        one!(out, width, gpd, gpd_ln_pdf, point, x, loc, scale, shape);
        one!(out, width, gpd, gpd_cdf, point, x, loc, scale, shape);
        one!(out, width, gpd, gpd_sf, point, x, loc, scale, shape);
        one!(out, width, gpd, gpd_quantile, point, p, loc, scale, shape);
    }
    Ok(())
}

fn scalar_values<T: PinFloat>(width: &str, out: &mut BTreeMap<String, String>) -> Check {
    distribution_values::<T>(width, out)?;
    return_values::<T>(width, out)?;
    record_values::<T>(width, out)?;
    for (point, shape) in [-0.2, 0.0, 0.2].into_iter().enumerate() {
        let [x, loc, scale, shape, _p, _period, _rate] = [
            3.0,
            1.0,
            2.0,
            shape,
            0.25 + f64::from(u32::try_from(point)?) * 0.25,
            10.0 + f64::from(u32::try_from(point)?) * 20.0,
            0.5,
        ]
        .map(T::from_f64);
        one!(out, width, moments, gev_mean, point, loc, scale, shape);
        one!(out, width, moments, gev_variance, point, loc, scale, shape);
        one!(out, width, moments, gpd_mean, point, loc, scale, shape);
        one!(out, width, moments, gpd_variance, point, loc, scale, shape);
        one!(out, width, lmoments, gev_l_kurtosis, point, shape);
        one!(out, width, lmoments, gpd_l_kurtosis, point, shape);
        one!(
            out,
            width,
            threshold,
            gpd_mean_excess,
            point,
            x,
            loc,
            scale,
            shape
        );
    }
    Ok(())
}

fn return_values<T: PinFloat>(width: &str, out: &mut BTreeMap<String, String>) -> Check {
    for (point, shape) in [-0.2, 0.0, 0.2].into_iter().enumerate() {
        let [x, loc, scale, shape, _p, period, rate] = [
            3.0,
            1.0,
            2.0,
            shape,
            0.25 + f64::from(u32::try_from(point)?) * 0.25,
            10.0 + f64::from(u32::try_from(point)?) * 20.0,
            0.5,
        ]
        .map(T::from_f64);
        one!(
            out,
            width,
            return_level,
            gev_return_level,
            point,
            period,
            loc,
            scale,
            shape
        );
        one!(
            out,
            width,
            return_level,
            gpd_return_level,
            point,
            period,
            rate,
            loc,
            scale,
            shape
        );
        one!(
            out,
            width,
            return_level,
            gev_return_period,
            point,
            x,
            loc,
            scale,
            shape
        );
        one!(
            out,
            width,
            return_level,
            gpd_return_period,
            point,
            x,
            rate,
            loc,
            scale,
            shape
        );
    }
    Ok(())
}

fn record_values<T: PinFloat>(width: &str, out: &mut BTreeMap<String, String>) -> Check {
    for (point, shape) in [-0.2, 0.0, 0.2].into_iter().enumerate() {
        let [_x, loc, scale, shape, _p, period, rate] = [
            3.0,
            1.0,
            2.0,
            shape,
            0.25 + f64::from(u32::try_from(point)?) * 0.25,
            10.0 + f64::from(u32::try_from(point)?) * 20.0,
            0.5,
        ]
        .map(T::from_f64);
        pin!(
            out,
            width,
            gev_return_level_gradient,
            point,
            ricemath_extreme::return_level::gev_return_level_gradient(period, loc, scale, shape)
                .map(Vec::from)
        );
        pin!(
            out,
            width,
            gpd_return_level_gradient,
            point,
            ricemath_extreme::return_level::gpd_return_level_gradient(
                period, rate, loc, scale, shape
            )
            .map(Vec::from)
        );
        for (name, result) in [
            (
                "gev_l_moments",
                ricemath_extreme::gev_l_moments(loc, scale, shape),
            ),
            (
                "gpd_l_moments",
                ricemath_extreme::gpd_l_moments(loc, scale, shape),
            ),
        ] {
            let v = result?;
            let bits: Vec<_> = [v.l1, v.l2, v.l3, v.t3]
                .map(|v| format!("{:016x}", v.bits()))
                .into();
            out.insert(format!("bits:{name}:{width}:{point}"), bits.join(","));
        }
    }
    Ok(())
}

fn current() -> Result<BTreeMap<String, String>, Box<dyn core::error::Error>> {
    let mut out = signatures()?;
    scalar_values::<f64>("f64", &mut out)?;
    scalar_values::<f32>("f32", &mut out)?;
    Ok(out)
}

fn differences(
    pinned: &BTreeMap<String, String>,
    actual: &BTreeMap<String, String>,
) -> Vec<String> {
    pinned
        .iter()
        .filter(|(key, value)| actual.get(*key) != Some(*value))
        .map(|(key, _)| key.clone())
        .collect()
}

#[test]
fn given_plain_baseline_when_called_then_signatures_and_bits_match() -> Check {
    let text =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain_api.txt"))?;
    let mut pinned = BTreeMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let (key, value) = line.split_once('\t').ok_or("invalid pin row")?;
        assert!(
            pinned.insert(key.to_owned(), value.to_owned()).is_none(),
            "duplicate {key}"
        );
    }
    assert!(!pinned.is_empty());
    for (key, signature) in pinned.iter().filter(|(key, signature)| {
        key.starts_with("rust:")
            && signature.contains("<T:Float>(")
            && signature
                .split("->")
                .next()
                .is_some_and(|inputs| !inputs.contains('['))
    }) {
        let name = key.rsplit(':').next().ok_or("missing pinned name")?;
        for width in ["f32", "f64"] {
            for point in 0..3 {
                assert!(
                    pinned.contains_key(&format!("bits:{name}:{width}:{point}")),
                    "missing normal point {point} for {name} {width}: {signature}"
                );
            }
        }
    }
    let faults = differences(&pinned, &current()?);
    assert!(
        faults.is_empty(),
        "plain API changed or missing: {faults:?}"
    );
    Ok(())
}

#[test]
fn given_changed_or_missing_pin_when_compared_then_function_is_named() -> Check {
    let mut before = BTreeMap::new();
    let mut after = BTreeMap::new();
    exports(
        "src/lib.rs",
        "\npub use gev::{gev_cdf};\n",
        &mut before,
        &BTreeSet::new(),
    )?;
    exports(
        "src/lib.rs",
        "\npub use gev::{\n gev_cdf, new_function,\n};\n",
        &mut after,
        &BTreeSet::new(),
    )?;
    assert_eq!(differences(&before, &after), Vec::<String>::new());
    let original = current()?;
    for key in [
        "rust:src/gev.rs:gev_cdf",
        "bits:gev_cdf:f64:0",
        "bits:gev_cdf:f32:0",
        "c:rm_extreme_gev_cdf",
    ] {
        let mut changed = original.clone();
        changed.insert(key.to_owned(), "changed".to_owned());
        assert_eq!(differences(&original, &changed), [key]);
        changed.remove(key);
        assert_eq!(differences(&original, &changed), [key]);
    }
    let pinned = BTreeMap::from([("bits:gev_cdf:f64:0".to_owned(), "original".to_owned())]);
    let mut actual = pinned.clone();
    actual.insert("bits:gev_cdf:f64:0".to_owned(), "changed".to_owned());
    assert_eq!(differences(&pinned, &actual), ["bits:gev_cdf:f64:0"]);
    actual.clear();
    assert_eq!(differences(&pinned, &actual), ["bits:gev_cdf:f64:0"]);
    actual = pinned.clone();
    actual.insert("new_function".to_owned(), "new".to_owned());
    assert_eq!(differences(&pinned, &actual), Vec::<String>::new());
    Ok(())
}

#[test]
fn given_scope_document_when_compared_then_every_public_function_is_classified() -> Check {
    let document = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/uncertainty-scope.md"),
    )?;
    for (key, signature) in signatures()?
        .iter()
        .filter(|(key, _)| key.starts_with("rust:") || key.starts_with("trait:"))
    {
        let prefix = format!("| `{key}` |");
        let rows: Vec<_> = document
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "scope row missing or duplicated for {key}");
        for row in rows {
            let fields: Vec<_> = row.split('|').map(str::trim).collect();
            assert_eq!(fields.len(), 6, "malformed scope row {key}");
            let decision = fields.get(2).ok_or("missing decision")?;
            assert!(
                *decision == "in scope"
                    || decision
                        .strip_prefix("out: ")
                        .is_some_and(|reason| !reason.trim().is_empty()),
                "unclassified {key}"
            );
            let scalar = key.starts_with("rust:")
                && signature.contains("<T:Float>(")
                && signature
                    .split("->")
                    .next()
                    .is_some_and(|inputs| !inputs.contains('['));
            assert_eq!(*decision == "in scope", scalar, "incorrect scope for {key}");
            assert!(
                fields.get(3).is_some_and(|limits| !limits.is_empty()),
                "limits missing {key}"
            );
            assert!(
                fields.get(4).is_some_and(|seams| !seams.is_empty()),
                "seams missing {key}"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "explicit baseline generator; writes only stdout"]
fn emit_plain_api() -> Check {
    use std::io::Write as _;
    let mut stdout = std::io::stdout().lock();
    for (key, value) in current()? {
        writeln!(stdout, "PIN\t{key}\t{value}")?;
    }
    Ok(())
}

// not here: error_kind: C-header function that gives a whole-number code of an error; no Rust number result to pin.
// not here: error_kind_name: C-header function that gives a text; a text has no bits to pin.
// not here: note_text: C-header function that gives a text; a text has no bits to pin.

#[test]
fn given_cargo_toml_when_read_then_libm_version_is_exact() -> Check {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))?;
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("libm"))
        .ok_or("libm line missing")?;
    assert!(
        line.replace(' ', "").contains("=\"=0.2.16\""),
        "libm must be pinned to =0.2.16: {line}"
    );
    Ok(())
}
