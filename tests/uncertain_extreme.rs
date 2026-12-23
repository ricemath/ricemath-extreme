//! Tests of the `_u` and `_propagate` forms: reference gradients, bits of the value, warnings,
//! seams (corner and jump), fixed-seed Monte Carlo runs, and input checks.

use ricemath_extreme::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_extreme::*;

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// A fixed-seed generator (xorshift64*), and normal draws by the Box-Muller method.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let r = u32::try_from(self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32).unwrap_or(0);
        (f64::from(r) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(2.0 * core::f64::consts::PI * b)
    }
}

fn mc_std(n: usize, f: impl Fn(&mut Rng) -> f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let v = f(&mut rng);
        s += v;
        s2 += v * v;
    }
    let nf = f64::from(u32::try_from(n).unwrap_or(1));
    let mean = s / nf;
    libm::sqrt(s2 / nf - mean * mean)
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * (b.abs().max(1e-3) + a.abs()) * 0.5 + 1e-13
}

fn is_gradient(name: &str) -> bool {
    name.contains("_return_level_gradient_")
}

fn is_part2(name: &str) -> bool {
    !is_gradient(name)
        && !name.starts_with("gev_ln")
        && !name.starts_with("gpd_ln")
        && [
            "gpd_variance",
            "gev_l",
            "gpd_l",
            "gev_return",
            "gpd_return",
            "gpd_mean_excess",
        ]
        .iter()
        .any(|p| name.starts_with(p))
}

#[test]
fn part2_reference_gradients_match_mpmath() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let name = f[0];
        if !is_part2(name) {
            continue;
        }
        let v: Vec<f64> = f[1..].iter().map(|s| s.parse().unwrap()).collect();
        let n = v.len() / 2;
        let g: Vec<f64> = match n {
            1 => {
                let r = if name == "gev_l_kurtosis" {
                    gev_l_kurtosis_propagate([v[0]], [0.0], None)
                } else {
                    gpd_l_kurtosis_propagate([v[0]], [0.0], None)
                };
                r.unwrap().gradient.to_vec()
            }
            3 => {
                let p = [v[0], v[1], v[2]];
                let sd = [0.0; 3];
                if name == "gpd_variance" {
                    gpd_variance_propagate(p, sd, None)
                        .unwrap()
                        .gradient
                        .to_vec()
                } else {
                    let k = usize::from(name.as_bytes()[name.len() - 1] - b'1');
                    let r = if name.starts_with("gev") {
                        gev_l_moments_propagate(p, sd, None)
                    } else {
                        gpd_l_moments_propagate(p, sd, None)
                    };
                    r.unwrap()[k].unwrap().gradient.to_vec()
                }
            }
            4 => {
                let p = [v[0], v[1], v[2], v[3]];
                let sd = [0.0; 4];
                let r = match name {
                    "gev_return_level" => gev_return_level_propagate(p, sd, None),
                    "gev_return_period" => gev_return_period_propagate(p, sd, None),
                    _ => gpd_mean_excess_propagate(p, sd, None),
                };
                r.unwrap().gradient.to_vec()
            }
            _ => {
                let p = [v[0], v[1], v[2], v[3], v[4]];
                let sd = [0.0; 5];
                let r = if name == "gpd_return_level" {
                    gpd_return_level_propagate(p, sd, None)
                } else {
                    gpd_return_period_propagate(p, sd, None)
                };
                r.unwrap().gradient.to_vec()
            }
        };
        for (i, got) in g.iter().enumerate() {
            let want = v[n + i];
            let tol = 1e-9 * want.abs().max(1e-6) + 1e-14;
            assert!(
                (got - want).abs() <= tol,
                "{line}: d{i} got {got} want {want}"
            );
        }
        rows += 1;
    }
    assert!(rows > 150);
}

#[test]
fn reference_gradients_match_mpmath() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if is_part2(f[0]) || is_gradient(f[0]) {
            continue;
        }
        let v: Vec<f64> = f[1..].iter().map(|s| s.parse().unwrap()).collect();
        let name = f[0];
        let g: Vec<f64> = if v.len() == 6 {
            let p = [v[0], v[1], v[2]];
            let sd = [0.0; 3];
            let g = match name {
                "gev_mean" => gev_mean_propagate(p, sd, None),
                "gev_variance" => gev_variance_propagate(p, sd, None),
                _ => gpd_mean_propagate(p, sd, None),
            };
            g.unwrap().gradient.to_vec()
        } else {
            let p = [v[0], v[1], v[2], v[3]];
            let sd = [0.0; 4];
            let g = match name {
                "gev_pdf" => gev_pdf_propagate(p, sd, None),
                "gev_ln_pdf" => gev_ln_pdf_propagate(p, sd, None),
                "gev_cdf" => gev_cdf_propagate(p, sd, None),
                "gev_sf" => gev_sf_propagate(p, sd, None),
                "gev_quantile" => gev_quantile_propagate(p, sd, None),
                "gpd_pdf" => gpd_pdf_propagate(p, sd, None),
                "gpd_ln_pdf" => gpd_ln_pdf_propagate(p, sd, None),
                "gpd_cdf" => gpd_cdf_propagate(p, sd, None),
                "gpd_sf" => gpd_sf_propagate(p, sd, None),
                _ => gpd_quantile_propagate(p, sd, None),
            };
            g.unwrap().gradient.to_vec()
        };
        let n = g.len();
        for i in 0..n {
            let want = v[n + i];
            let got = g[i];
            let tol = 1e-9 * want.abs().max(1e-6) + 1e-14;
            assert!(
                (got - want).abs() <= tol,
                "{name} {line}: d{i} got {got} want {want}"
            );
        }
        rows += 1;
    }
    assert!(rows > 150);
}

#[test]
fn value_has_the_bits_of_the_plain_result_and_exact_inputs_give_std_0() {
    let r = gev_cdf_u(m(1.0, 0.0), m(0.0, 0.0), m(1.0, 0.0), m(0.1, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        gev_cdf(1.0_f64, 0.0, 1.0, 0.1).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    assert!(r.warning.is_none());
    let r = gpd_quantile_u(m(0.9, 0.01), m(0.0, 0.1), m(1.0, 0.1), m(0.2, 0.01)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        gpd_quantile(0.9_f64, 0.0, 1.0, 0.2).unwrap().to_bits()
    );
    assert!(r.std_dev > 0.0);
    let f = Measured::new(1.5_f32, 0.01).unwrap();
    let e = Measured::exact;
    let r = gev_pdf_u(f, e(0.0_f32), e(1.0), e(0.1)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        gev_pdf(1.5_f32, 0.0, 1.0, 0.1).unwrap().to_bits()
    );
    assert!(r.std_dev > 0.0);
    let r = gev_variance_u(m(0.0, 0.0), m(1.0, 0.0), m(0.2, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        gev_variance(0.0_f64, 1.0, 0.2).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn near_limit_warnings_name_the_input() {
    let w = |r: Result<uncertain::Uncertain<f64>, UncertainError>| r.unwrap().warning.unwrap();
    let r = gev_cdf_u(m(1.0, 0.0), m(0.0, 0.0), m(1.0, 0.6), m(0.1, 0.0));
    let warn = w(r);
    assert_eq!(warn.kind, WarningKind::NearLimit);
    assert_eq!(warn.input, "scale");
    assert_eq!(format!("{warn}"), "near_limit: scale");
    let warn = w(gpd_quantile_u(
        m(0.99, 0.01),
        m(0.0, 0.0),
        m(1.0, 0.0),
        m(0.1, 0.0),
    ));
    assert_eq!(warn.input, "p");
    let warn = w(gpd_mean_u(m(0.0, 0.0), m(1.0, 0.0), m(0.9, 0.06)));
    assert_eq!(warn.input, "shape");
    let warn = w(gev_variance_u(m(0.0, 0.0), m(1.0, 0.0), m(0.45, 0.03)));
    assert_eq!(warn.input, "shape");
    let warn = w(gev_mean_u(m(0.0, 0.0), m(1.0, 0.0), m(0.9, 0.06)));
    assert_eq!(warn.input, "shape");
    let far = gev_mean_u(m(0.0, 0.1), m(1.0, 0.1), m(0.2, 0.01)).unwrap();
    assert!(far.warning.is_none());
}

#[test]
fn a_corner_at_the_lower_end_of_the_gpd_is_not_below_the_monte_carlo_value() {
    // gpd_cdf at the threshold: slope 1/scale above it, 0 below it; no step.
    let r = gpd_cdf_u(m(1.0, 0.1), m(1.0, 0.0), m(1.0, 0.0), m(0.1, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "x");
    let mc = mc_std(100_000, |g| {
        gpd_cdf(1.0 + 0.1 * g.normal(), 1.0, 1.0, 0.1).unwrap()
    });
    assert!(r.std_dev >= 0.99 * mc, "{} {}", r.std_dev, mc);
    // below the threshold, within 2 sd
    let r = gpd_sf_u(m(0.9, 0.1), m(1.0, 0.0), m(1.0, 0.0), m(0.1, 0.0)).unwrap();
    let mc = mc_std(100_000, |g| {
        gpd_sf(0.9 + 0.1 * g.normal(), 1.0, 1.0, 0.1).unwrap()
    });
    assert!(r.warning.is_some());
    assert!(r.std_dev >= 0.99 * mc, "{} {}", r.std_dev, mc);
    // linked x and loc: x - loc is exact, so no seam is near.
    let c = [
        [1.0, 1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let p = gpd_cdf_propagate([1.2_f64, 1.0, 1.0, 0.1], [0.1, 0.1, 0.0, 0.0], Some(&c)).unwrap();
    assert_eq!(p.output.std_dev, 0.0);
    assert!(p.output.warning.is_none());
}

#[test]
fn a_jump_makes_the_output_unavailable() {
    // The density jumps from 0 to 1/scale at the threshold: one output, so an error.
    let r = gpd_pdf_u(m(1.0, 0.1), m(1.0, 0.0), m(1.0, 0.0), m(0.1, 0.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
    let r = gpd_ln_pdf_u(m(1.05, 0.1), m(1.0, 0.0), m(1.0, 0.0), m(0.1, 0.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
    let r = gev_ln_pdf_u(m(-1.9, 0.1), m(0.0, 0.0), m(1.0, 0.0), m(0.5, 0.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
    // The GEV density at the lower end for shape 0.5 has no step: normal result with a warning.
    let r = gev_pdf_u(m(-1.9, 0.1), m(0.0, 0.0), m(1.0, 0.0), m(0.5, 0.0)).unwrap();
    assert!(r.warning.is_some());
    // a quantile at p = 1 has an infinite slope in p
    let r = gev_quantile_u(m(1.0, 0.01), m(0.0, 0.0), m(1.0, 0.0), m(-0.2, 0.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = gev_quantile_u(m(1.0, 0.0), m(0.0, 0.1), m(1.0, 0.0), m(-0.2, 0.0)).unwrap();
    assert_eq!(r.value, 5.0);
    assert!((r.std_dev - 0.1).abs() < 1e-15);
    let r = gev_quantile_propagate([1.0, 0.0, 1.0, -0.2], [0.0; 4], None);
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
}

#[test]
fn std_dev_and_correlation_are_checked() {
    assert!(Measured::new(1.0_f64, -0.1).is_err());
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    let r = gev_cdf_propagate([1.0_f64, 0.0, 1.0, 0.1], [0.0, f64::NAN, 0.0, 0.0], None);
    assert_eq!(r.unwrap_err(), UncertainError::BadStdDev { input: "loc" });
    let mut c = [[0.0; 3]; 3];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let ok = gpd_mean_propagate([0.0_f64, 1.0, 0.1], [0.1; 3], Some(&c));
    assert!(ok.is_ok());
    let mut bad = c;
    bad[0][1] = 0.5;
    assert!(matches!(
        gpd_mean_propagate([0.0_f64, 1.0, 0.1], [0.1; 3], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let mut bad = c;
    bad[0][0] = 2.0;
    assert!(gpd_mean_propagate([0.0_f64, 1.0, 0.1], [0.1; 3], Some(&bad)).is_err());
    let mut bad = c;
    bad[0][1] = 0.9;
    bad[1][0] = 0.9;
    bad[1][2] = -0.9;
    bad[2][1] = -0.9;
    bad[0][2] = 0.9;
    bad[2][0] = 0.9;
    assert!(matches!(
        gpd_mean_propagate([0.0_f64, 1.0, 0.1], [0.1; 3], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    // the plain error comes through
    assert!(matches!(
        gev_mean_u(m(0.0, 0.1), m(1.0, 0.1), m(1.5, 0.0)),
        Err(UncertainError::Plain(Error::NoValue { .. }))
    ));
}

#[test]
fn monte_carlo_agrees_for_five_functions() {
    let n = 100_000;
    // gev_cdf with linked x and loc (correlation 0.8)
    let rho = 0.8_f64;
    let (sx, sl) = (0.05, 0.04);
    let mut c = [[0.0; 4]; 4];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    c[0][1] = rho;
    c[1][0] = rho;
    let p = gev_cdf_propagate([1.0_f64, 0.2, 1.1, 0.15], [sx, sl, 0.03, 0.02], Some(&c)).unwrap();
    let mc = mc_std(n, |g| {
        let (z1, z2, z3, z4) = (g.normal(), g.normal(), g.normal(), g.normal());
        let x = 1.0 + sx * z1;
        let loc = 0.2 + sl * (rho * z1 + libm::sqrt(1.0 - rho * rho) * z2);
        gev_cdf(x, loc, 1.1 + 0.03 * z3, 0.15 + 0.02 * z4).unwrap()
    });
    assert!(
        close(p.output.std_dev, mc, 0.03),
        "{} {}",
        p.output.std_dev,
        mc
    );
    // gev_quantile
    let r = gev_quantile_u(m(0.9, 0.01), m(10.0, 0.5), m(2.0, 0.1), m(-0.1, 0.02)).unwrap();
    let mc = mc_std(n, |g| {
        gev_quantile(
            0.9 + 0.01 * g.normal(),
            10.0 + 0.5 * g.normal(),
            2.0 + 0.1 * g.normal(),
            -0.1 + 0.02 * g.normal(),
        )
        .unwrap()
    });
    assert!(close(r.std_dev, mc, 0.03), "{} {}", r.std_dev, mc);
    // gpd_pdf
    let r = gpd_pdf_u(m(2.0, 0.05), m(0.0, 0.01), m(1.5, 0.05), m(0.2, 0.02)).unwrap();
    let mc = mc_std(n, |g| {
        gpd_pdf(
            2.0 + 0.05 * g.normal(),
            0.01 * g.normal(),
            1.5 + 0.05 * g.normal(),
            0.2 + 0.02 * g.normal(),
        )
        .unwrap()
    });
    assert!(close(r.std_dev, mc, 0.03), "{} {}", r.std_dev, mc);
    // gev_mean
    let r = gev_mean_u(m(1.0, 0.05), m(2.0, 0.05), m(0.1, 0.02)).unwrap();
    let mc = mc_std(n, |g| {
        gev_mean(
            1.0 + 0.05 * g.normal(),
            2.0 + 0.05 * g.normal(),
            0.1 + 0.02 * g.normal(),
        )
        .unwrap()
    });
    assert!(close(r.std_dev, mc, 0.03), "{} {}", r.std_dev, mc);
    // gpd_sf
    let r = gpd_sf_u(m(3.0, 0.05), m(0.5, 0.01), m(1.5, 0.05), m(-0.1, 0.02)).unwrap();
    let mc = mc_std(n, |g| {
        gpd_sf(
            3.0 + 0.05 * g.normal(),
            0.5 + 0.01 * g.normal(),
            1.5 + 0.05 * g.normal(),
            -0.1 + 0.02 * g.normal(),
        )
        .unwrap()
    });
    assert!(close(r.std_dev, mc, 0.03), "{} {}", r.std_dev, mc);
}

#[test]
fn the_gradient_is_continuous_across_shape_zero() {
    for (a, b) in [(1e-9, 0.0), (-1e-9, 0.0)] {
        let s = [0.0; 4];
        let ga = gev_pdf_propagate([1.0_f64, 0.0, 1.0, a], s, None)
            .unwrap()
            .gradient;
        let gb = gev_pdf_propagate([1.0_f64, 0.0, 1.0, b], s, None)
            .unwrap()
            .gradient;
        for i in 0..4 {
            assert!((ga[i] - gb[i]).abs() < 1e-7, "{i} {} {}", ga[i], gb[i]);
        }
        let ga = gev_variance_propagate([0.0_f64, 1.0, a], [0.0; 3], None)
            .unwrap()
            .gradient;
        let gb = gev_variance_propagate([0.0_f64, 1.0, b], [0.0; 3], None)
            .unwrap()
            .gradient;
        for i in 0..3 {
            assert!((ga[i] - gb[i]).abs() < 1e-7);
        }
    }
}
