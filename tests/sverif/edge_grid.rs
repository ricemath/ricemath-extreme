//! Fresh O/S agreement, covariance and integer-control slots, switch grid and route map.
use super::call;
use ricemath_extreme::{Error, Float, likelihood::*, moments::*, return_level::*, threshold::*};
use std::collections::{BTreeMap, BTreeSet};

const EDGE: &str = include_str!("generated/edge_points.tsv");
const FRESH: &str = include_str!("generated/fresh_points.tsv");

fn rows(text: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    text.lines().skip(2).map(|s| s.split('\t').collect())
}
fn nums(s: &str) -> Vec<f64> {
    s.split(',').filter_map(|v| v.parse().ok()).collect()
}

/// Replays one kind of generated edge row; returns the functions seen.
fn edge<T: Float>(kind: &str, mode: &str) -> BTreeSet<&'static str> {
    assert!(EDGE.starts_with("# generator: tools/sverif/edge_points.py "));
    let mut seen = BTreeSet::new();
    for f in rows(EDGE).filter(|f| f[0] == kind && f[1] == mode) {
        let d: Vec<T> = nums(f[3]).into_iter().map(T::from_f64).collect();
        let args = nums(&f[4..9].join(","));
        let a = core::array::from_fn(|i| T::from_f64(args.get(i).copied().unwrap_or(f64::NAN)));
        let (o, scale, k) = (nums(f[9]), nums(f[10]), nums(f[11])[0]);
        let values = call(f[2], &d, a).unwrap_or_else(|e| panic!("{f:?}: {e:?}"));
        assert_eq!(values.len(), o.len(), "{f:?}");
        for (i, y) in values.iter().enumerate() {
            let bound = k * T::EPSILON.to_f64() * scale[i];
            if mode == "os" {
                let s = nums(f[12])[i];
                // Given a quantile-integral or second-solver route, then O and S agree first.
                assert!((o[i] - s).abs() <= k * f64::EPSILON * scale[i], "O/S {f:?}");
                assert!(
                    (y.to_f64() - s).abs() <= bound + (o[i] - s).abs(),
                    "S {f:?}: {y}"
                );
            }
            assert!(
                (y.to_f64() - o[i]).abs() <= bound,
                "{f:?}: got {y}, bound {bound}"
            );
        }
        seen.insert(f[2]);
    }
    seen
}
fn os_routes<T: Float>(kind: &str) {
    let seen = edge::<T>(kind, "os");
    for name in [
        "gev_fit_pwm",
        "gpd_fit_pwm",
        "gev_mean",
        "gpd_variance",
        "gev_l_moments",
    ] {
        assert!(seen.contains(name), "{name}");
    }
    assert_eq!(seen.len(), 13);
}
fn grid<T: Float>(kind: &str) {
    assert_eq!(edge::<T>(kind, "grid").len(), 10);
}
#[test]
fn quantile_integral_and_second_solver_os_f64() {
    os_routes::<f64>("float64");
}
#[test]
fn quantile_integral_and_second_solver_os_f32() {
    os_routes::<f32>("float32");
}
#[test]
fn switch_and_subnormal_grid_f64() {
    grid::<f64>("float64");
}
#[test]
fn switch_and_subnormal_grid_f32() {
    grid::<f32>("float32");
}

fn invalid<V>(r: &Result<V, Error>, field: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == field)
}
fn covariance_and_controls<T: Float>() {
    let v = |x: f64| T::from_f64(x);
    let base = [[0.01, 0.0, 0.0], [0.0, 0.02, 0.0], [0.0, 0.0, 0.001]].map(|r| r.map(v));
    let (p, z) = (v(17.3), v(1.7));
    let (loc, rate, scale, shape) = (v(1.37), v(0.37), v(2.71), v(0.13));
    for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
        for (i, j) in (0..3).flat_map(|i| (0..3).map(move |j| (i, j))) {
            let mut c = base;
            c[i][j] = bad;
            assert!(invalid(
                &gev_return_level_variance(p, loc, scale, shape, &c),
                "cov"
            ));
            assert!(invalid(
                &gpd_return_level_variance(p, rate, loc, scale, shape, &c),
                "cov"
            ));
            assert!(invalid(
                &gev_return_level_interval(p, loc, scale, shape, &c, z),
                "cov"
            ));
            let r = gpd_return_level_interval(p, rate, loc, scale, shape, &c, z);
            assert!(invalid(&r, "cov"), "({i},{j})");
        }
    }
    // Integer controls cannot hold NaN or infinity; their out-of-range values are the edge.
    let sample = rows(FRESH)
        .find(|f| f[1] == "hill_estimator")
        .map(|f| nums(f[2]).into_iter().map(T::from_f64).collect::<Vec<T>>())
        .unwrap();
    let n = sample.len();
    let th = v(0.73);
    assert!(invalid(&runs_cluster_count(&sample, th, 0), "run"));
    assert!(invalid(&runs_extremal_index(&sample, th, 0), "run"));
    for k in [0, n, usize::MAX] {
        assert!(invalid(&hill_estimator(&sample, k), "k"), "hill {k}");
        assert!(invalid(&moment_estimator(&sample, k), "k"), "moment {k}");
        assert!(
            invalid(&pickands_estimator(&sample, k), "k"),
            "pickands {k}"
        );
    }
    let r = gev_r_largest_log_likelihood(&sample, 0, loc, scale, shape);
    assert!(invalid(&r, "r"));
    let r = gev_r_largest_log_likelihood(&sample, n + 1, loc, scale, shape);
    assert!(invalid(&r, "r"));
    assert!(matches!(
        gev_mean(v(0.0), v(1.0), v(1.5)),
        Err(Error::NoValue { .. })
    ));
}
#[test]
fn covariance_and_integer_controls_f64() {
    covariance_and_controls::<f64>();
}
#[test]
fn covariance_and_integer_controls_f32() {
    covariance_and_controls::<f32>();
}

#[test]
fn route_map_names_each_component() {
    let report = include_str!("../../docs/sverif/report.md");
    let mut map = BTreeMap::new();
    for line in report.lines().filter(|s| s.starts_with("| route | ")) {
        let f: Vec<_> = line.split('|').map(str::trim).collect();
        assert!(
            map.insert((f[2], f[3].parse::<usize>().unwrap()), f[4])
                .is_none()
        );
    }
    let mut external: BTreeMap<_, Vec<bool>> = BTreeMap::new();
    for f in rows(FRESH) {
        let xs: Vec<_> = f[11].split(',').map(|x| x != "-").collect();
        let seen = external
            .entry(f[1])
            .or_insert_with(|| vec![false; xs.len()]);
        assert_eq!(seen.len(), xs.len(), "{}", f[1]);
        seen.iter_mut().zip(xs).for_each(|(s, x)| *s |= x);
    }
    assert_eq!(external.len(), 51);
    let s_route: BTreeSet<_> = rows(EDGE).filter(|f| f[1] == "os").map(|f| f[2]).collect();
    let components: usize = external.values().map(Vec::len).sum();
    assert_eq!(map.len(), components);
    for (name, xs) in &external {
        for (i, &x) in xs.iter().enumerate() {
            let routes = map.get(&(*name, i)).unwrap_or_else(|| panic!("{name} {i}"));
            assert!(routes.chars().all(|c| "OXSP".contains(c)), "{name}");
            assert!(routes.starts_with('O') && routes.ends_with('P'), "{name}");
            assert_eq!(routes.contains('X'), x, "X claim {name} {i}");
            assert_eq!(
                routes.contains('S'),
                s_route.contains(name),
                "S claim {name}"
            );
        }
    }
}
