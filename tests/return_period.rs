//! Return-period and normal-interval oracle replays and inverse properties.
use ricemath_extreme::return_level::{
    gev_return_level, gev_return_level_interval, gev_return_period, gpd_return_level,
    gpd_return_level_interval, gpd_return_period,
};
use ricemath_extreme::{Error, Float};

fn properties<T: Float>() -> Result<(), Error> {
    let t = T::from_f64;
    let zero = [[T::ZERO; 3]; 3];
    let cov = [
        [t(0.01), T::ZERO, T::ZERO],
        [T::ZERO, t(0.02), T::ZERO],
        [T::ZERO, T::ZERO, t(0.001)],
    ];
    for shape in [-0.1, -1e-12, 0.0, 0.1, 1.0].map(t) {
        for period in [2.0, 10.0, 100.0, 1e4, 1e6].map(t) {
            let level = gev_return_level(period, T::ZERO, T::ONE, shape)?;
            let back = gev_return_period(level, T::ZERO, T::ONE, shape)?;
            assert!((back - period).abs() <= t(64.0) * T::EPSILON * period);
            let level_g = gpd_return_level(period, T::ONE, T::ZERO, T::ONE, shape)?;
            let back = gpd_return_period(level_g, T::ONE, T::ZERO, T::ONE, shape)?;
            assert!((back - period).abs() <= t(64.0) * T::EPSILON * period);
            let [lo, hi] =
                gev_return_level_interval(period, T::ZERO, T::ONE, shape, &cov, t(1.96))?;
            assert!(
                ((lo + hi) * T::HALF - level).abs()
                    <= t(4.0) * T::EPSILON * level.abs().max(T::ONE)
            );
            let [lo, hi] =
                gpd_return_level_interval(period, T::ONE, T::ZERO, T::ONE, shape, &cov, t(2.576))?;
            assert!(
                ((lo + hi) * T::HALF - level_g).abs()
                    <= t(4.0) * T::EPSILON * level_g.abs().max(T::ONE)
            );
            {
                let c = zero;
                assert_eq!(
                    gev_return_level_interval(period, T::ZERO, T::ONE, shape, &c, t(1.96))?,
                    [level; 2]
                );
                assert_eq!(
                    gpd_return_level_interval(
                        period,
                        T::ONE,
                        T::ZERO,
                        T::ONE,
                        shape,
                        &c,
                        t(2.576)
                    )?,
                    [level_g; 2]
                );
            }
        }
    }
    Ok(())
}

#[test]
fn route_p_round_trips_and_zero_width() -> Result<(), Error> {
    properties::<f64>()?;
    properties::<f32>()
}

#[test]
fn support_and_input_order() -> Result<(), Error> {
    assert_eq!(gev_return_period(-2.0_f64, 0.0, 1.0, 1.0)?, 1.0);
    assert!(matches!(
        gev_return_period(2.0_f64, 0.0, 1.0, -0.5),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        gpd_return_period(-1.0_f64, 0.5, 0.0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "level", .. })
    ));
    assert!(matches!(
        gev_return_period(f64::NAN, f64::NAN, 0.0, 0.0),
        Err(Error::InvalidInput { name: "level", .. })
    ));
    Ok(())
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 4];
    let mut errors = [0; 4];
    let mut xs = [0; 4];
    for line in text
        .lines()
        .filter(|l| !l.starts_with("function") && !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 15);
        let num = |i: usize| T::from_f64(f[i].parse().unwrap_or(f64::NAN));
        let a: [T; 5] = core::array::from_fn(|i| num(i + 2));
        let c: Vec<T> = f[8]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap_or(f64::NAN)))
            .collect();
        let cov = core::array::from_fn(|i| {
            core::array::from_fn(|j| c.get(i * 3 + j).copied().unwrap_or(T::NAN))
        });
        let comp = f[1].parse::<usize>().unwrap_or(0);
        let (index, got) = match f[0] {
            "gev_return_period" => (0, gev_return_period(a[0], a[1], a[2], a[3])),
            "gpd_return_period" => (1, gpd_return_period(a[0], a[1], a[2], a[3], a[4])),
            "gev_return_level_interval" => (
                2,
                gev_return_level_interval(a[0], a[1], a[2], a[3], &cov, num(7)).map(|r| r[comp]),
            ),
            "gpd_return_level_interval" => (
                3,
                gpd_return_level_interval(a[0], a[1], a[2], a[3], a[4], &cov, num(7))
                    .map(|r| r[comp]),
            ),
            _ => panic!("unknown function {}", f[0]),
        };
        counts[index] += 1;
        if f[9] == "-" {
            let y = got.map_or(f64::NAN, Float::to_f64);
            let parse = |i: usize| f[i].parse::<f64>().unwrap_or(f64::NAN);
            let bound = parse(13) * T::EPSILON.to_f64() * parse(12);
            assert!(
                (y - parse(10)).abs() <= bound,
                "{line}: got {y:e}, bound {bound:e}"
            );
            assert!(
                (y - parse(14)).abs() <= bound + 1e-6 * parse(12),
                "route X: {line}: {y:e}"
            );
            xs[index] += 1;
        } else {
            errors[index] += 1;
            match f[9].strip_prefix("InvalidInput:") {
                Some(n) => assert!(
                    matches!(got, Err(Error::InvalidInput { name, .. }) if name == n),
                    "{line}: {got:?}"
                ),
                None => assert!(matches!(got, Err(Error::NoValue { .. })), "{line}: {got:?}"),
            }
        }
    }
    assert_eq!(counts, [36, 40, 43, 46]);
    assert_eq!(errors, [6, 10, 13, 16]);
    assert_eq!(xs, [30; 4]);
}

#[test]
fn route_o_x_f64() {
    replay::<f64>(include_str!("data/return_period.tsv"));
}

#[test]
fn route_o_x_f32() {
    replay::<f32>(include_str!("data/return_period_f32.tsv"));
}

#[test]
fn overflow_is_no_value() {
    fn check<T: Float>() {
        let c = [[T::ONE, T::ZERO, T::ZERO], [T::ZERO; 3], [T::ZERO; 3]];
        assert!(matches!(
            gev_return_period(T::MAX, T::ZERO, T::ONE, T::ZERO),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gpd_return_period(T::MAX, T::ONE, T::ZERO, T::ONE, T::ZERO),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gev_return_level_interval(T::TWO, T::MAX, T::ONE, T::ZERO, &c, T::MAX),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            gpd_return_level_interval(T::TWO, T::ONE, T::MAX, T::ONE, T::ZERO, &c, T::MAX),
            Err(Error::NoValue { .. })
        ));
    }
    check::<f64>();
    check::<f32>();
}
