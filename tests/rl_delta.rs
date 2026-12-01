//! Replays of the return-level gradients and delta-method variances (route O from
//! `tests/data/rl_delta.tsv` and its f32 twin, route X from the same rows, route P below).
use ricemath_extreme::Error;
use ricemath_extreme::Float;
use ricemath_extreme::return_level::{
    gev_return_level_gradient, gev_return_level_variance, gpd_return_level_gradient,
    gpd_return_level_variance,
};

const F64: &str = include_str!("data/rl_delta.tsv");
const F32: &str = include_str!("data/rl_delta_f32.tsv");

struct Row {
    function: String,
    comp: usize,
    a: [f64; 5],
    cov: Option<[[f64; 3]; 3]>,
    error: String,
    o: f64,
    scale: f64,
    k: f64,
    x: Option<f64>,
}

fn num(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
}

fn parse(text: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next().map(|l| l.split('\t').count()), Some(14));
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 14, "bad row {l:?}");
            let mut a = [f64::NAN; 5];
            for (slot, s) in a.iter_mut().zip(&f[2..7]) {
                *slot = num(s);
            }
            let cov = (f[7] != "-").then(|| {
                let c: Vec<f64> = f[7].split(',').map(num).collect();
                assert_eq!(c.len(), 6);
                [[c[0], c[1], c[2]], [c[1], c[3], c[4]], [c[2], c[4], c[5]]]
            });
            Row {
                function: f[0].to_string(),
                comp: f[1].parse().unwrap_or(0),
                a,
                cov,
                error: f[8].to_string(),
                o: num(f[9]),
                scale: num(f[11]),
                k: num(f[12]),
                x: (f[13] != "-").then(|| num(f[13])),
            }
        })
        .collect()
}

fn cov_t<T: Float>(c: &[[f64; 3]; 3]) -> [[T; 3]; 3] {
    c.map(|r| r.map(T::from_f64))
}

fn run<T: Float>(r: &Row) -> Result<T, Error> {
    let a = r.a.map(T::from_f64);
    let c = r.cov.as_ref().map(cov_t::<T>);
    match (r.function.as_str(), c) {
        ("gev_return_level_gradient", _) => {
            gev_return_level_gradient(a[0], a[1], a[2], a[3]).map(|g| g[r.comp])
        }
        ("gpd_return_level_gradient", _) => {
            gpd_return_level_gradient(a[0], a[1], a[2], a[3], a[4]).map(|g| g[r.comp])
        }
        ("gev_return_level_variance", Some(c)) => {
            gev_return_level_variance(a[0], a[1], a[2], a[3], &c)
        }
        ("gpd_return_level_variance", Some(c)) => {
            gpd_return_level_variance(a[0], a[1], a[2], a[3], a[4], &c)
        }
        _ => panic!("unknown row {}", r.function),
    }
}

/// Returns (rows, error rows, x rows) of `function`.
fn replay<T: Float>(text: &str, function: &str) -> (usize, usize, usize) {
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    for r in parse(text).iter().filter(|r| r.function == function) {
        rows += 1;
        let got = run::<T>(r);
        let at = format!("{function} comp={} a={:?}", r.comp, r.a);
        if r.error != "-" {
            errors += 1;
            let ok = match r.error.strip_prefix("InvalidInput:") {
                Some(n) => matches!(&got, Err(Error::InvalidInput { name, .. }) if *name == n),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            assert!(ok, "{at}: want {}, got {got:?}", r.error);
            continue;
        }
        let y = got.map(Float::to_f64).unwrap_or(f64::NAN);
        let bound = r.k * T::EPSILON.to_f64() * r.scale;
        assert!(
            (y - r.o).abs() <= bound,
            "{at}: got {y:e}, oracle {:e}",
            r.o
        );
        if let Some(x) = r.x {
            xs += 1;
            assert!(
                (y - x).abs() <= bound + 1e-6 * r.scale,
                "{at}: route X {x:e}, got {y:e}"
            );
        }
    }
    (rows, errors, xs)
}

fn both(function: &str, rows: usize, errors: usize) {
    assert_eq!(replay::<f64>(F64, function), (rows, errors, rows - errors));
    assert_eq!(replay::<f32>(F32, function), (rows, errors, rows - errors));
}

#[test]
fn gev_gradient_rows() {
    both("gev_return_level_gradient", 49, 9);
}

#[test]
fn gev_variance_rows() {
    both("gev_return_level_variance", 52, 12);
}

#[test]
fn gpd_gradient_rows() {
    both("gpd_return_level_gradient", 51, 11);
}

#[test]
fn gpd_variance_rows() {
    both("gpd_return_level_variance", 54, 14);
}

#[test]
fn route_p_zero_shape_gradients() -> Result<(), Error> {
    for period in [2.0_f64, 10.0, 1e4] {
        let ly = (-(-1.0 / period).ln_1p()).ln();
        let g = gev_return_level_gradient(period, 0.0, 1.5, 0.0)?;
        assert!((g[0] - 1.0).abs() < 1e-15);
        assert!((g[1] + ly).abs() <= 1e-14 * ly.abs().max(1.0));
        assert!((g[2] - 1.5 * ly * ly / 2.0).abs() <= 1e-14 * g[2].abs());
        let l = (period * 0.5).ln();
        let g = gpd_return_level_gradient(period, 0.5, 0.0, 1.5, 0.0)?;
        assert!((g[0] - 1.5 / 0.5).abs() < 1e-14);
        assert!((g[1] - l).abs() <= 1e-14 * l.abs().max(1.0));
        assert!((g[2] - 1.5 * l * l / 2.0).abs() <= 1e-14 * g[2].abs().max(1e-300));
    }
    Ok(())
}

#[test]
fn route_p_diagonal_covariance() -> Result<(), Error> {
    let d = [[0.3, 0.0, 0.0], [0.0, 0.2, 0.0], [0.0, 0.0, 0.1]];
    for shape in [-0.3, 0.0, 0.4] {
        let g = gev_return_level_gradient(50.0_f64, 1.0, 2.0, shape)?;
        let want = g[0] * g[0] * 0.3 + g[1] * g[1] * 0.2 + g[2] * g[2] * 0.1;
        let v = gev_return_level_variance(50.0_f64, 1.0, 2.0, shape, &d)?;
        assert!((v - want).abs() <= 1e-14 * want);
        let g = gpd_return_level_gradient(50.0_f64, 0.2, 1.0, 2.0, shape)?;
        let want = g[0] * g[0] * 0.3 + g[1] * g[1] * 0.2 + g[2] * g[2] * 0.1;
        let v = gpd_return_level_variance(50.0_f64, 0.2, 1.0, 2.0, shape, &d)?;
        assert!((v - want).abs() <= 1e-14 * want);
    }
    Ok(())
}
