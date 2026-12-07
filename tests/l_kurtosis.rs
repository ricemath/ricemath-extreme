//! Replay of the generated L-kurtosis references and distribution properties.

use ricemath_extreme::lmoments::{gev_l_kurtosis, gpd_l_kurtosis};
use ricemath_extreme::{Error, Float};

fn check_file<T: Float>(suffix: &str) {
    let path = format!(
        "{}/tests/data/l_kurtosis{suffix}.tsv",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("generated L-kurtosis data");
    let eps = T::EPSILON.to_f64();
    let mut values = 0;
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, shape, expected_error, oracle, scale, k, route_x] = fields.as_slice() else {
            panic!("malformed fixture row: {line}");
        };
        let shape = match *shape {
            "nan" => T::NAN,
            "inf" => T::INFINITY,
            text => T::from_f64(text.parse().expect("shape")),
        };
        let actual = match *function {
            "gev_l_kurtosis" => gev_l_kurtosis(shape),
            "gpd_l_kurtosis" => gpd_l_kurtosis(shape),
            _ => panic!("unknown function {function}"),
        };
        if *expected_error != "-" {
            match (*expected_error, actual) {
                ("InvalidInput:shape", Err(Error::InvalidInput { name: "shape", .. }))
                | ("NoValue", Err(Error::NoValue { .. })) => errors += 1,
                (_, result) => panic!("{function}({shape}): unexpected {result:?}"),
            }
            continue;
        }
        let got = actual.unwrap_or_else(|error| panic!("{function}({shape}): {error}"));
        let oracle = oracle.parse::<f64>().expect("oracle");
        let scale = scale.parse::<f64>().expect("scale");
        let k = k.parse::<f64>().expect("k");
        let bound = k * eps * scale;
        assert!(
            (got.to_f64() - oracle).abs() <= bound,
            "{function}({shape}): {got} vs {oracle}, bound {bound}"
        );
        let route_x = route_x.parse::<f64>().expect("route X");
        assert!(
            (got.to_f64() - route_x).abs() <= bound,
            "route X {function}({shape}): {got} vs {route_x}, bound {bound}"
        );
        values += 1;
    }
    assert_eq!((values, errors), (26, 8));
}

#[test]
fn route_o_x_f64() {
    check_file::<f64>("");
}

#[test]
fn route_o_x_f32() {
    check_file::<f32>("_f32");
}

fn properties<T: Float>() {
    let gumbel = T::from_f64(16.0 - 10.0 * 3.0_f64.log2());
    let exponential = T::from_f64(1.0 / 6.0);
    assert!((gev_l_kurtosis(T::ZERO).unwrap() - gumbel).abs() <= T::from_f64(32.0) * T::EPSILON);
    assert!(
        (gpd_l_kurtosis(T::ZERO).unwrap() - exponential).abs() <= T::from_f64(2.0) * T::EPSILON
    );
    for shape in [-0.9, -0.5, -0.1, 0.0, 0.1, 0.5, 0.9] {
        let shape = T::from_f64(shape);
        for (t4, t3) in [
            (
                gev_l_kurtosis(shape).unwrap(),
                ricemath_extreme::lmoments::gev_l_moments(T::ZERO, T::ONE, shape)
                    .unwrap()
                    .t3,
            ),
            (
                gpd_l_kurtosis(shape).unwrap(),
                ricemath_extreme::lmoments::gpd_l_moments(T::ZERO, T::ONE, shape)
                    .unwrap()
                    .t3,
            ),
        ] {
            let lower = (T::from_f64(5.0) * t3 * t3 - T::ONE) / T::from_f64(4.0);
            assert!(
                t4 + T::from_f64(16.0) * T::EPSILON >= lower,
                "shape={shape}, t4={t4}, lower={lower}"
            );
        }
    }
    for (zero, near) in [
        (
            gev_l_kurtosis(T::ZERO).unwrap(),
            gev_l_kurtosis(T::from_f64(1e-8)).unwrap(),
        ),
        (
            gpd_l_kurtosis(T::ZERO).unwrap(),
            gpd_l_kurtosis(T::from_f64(1e-8)).unwrap(),
        ),
    ] {
        assert!((zero - near).abs() <= T::from_f64(1e-6));
    }
}

#[test]
fn route_p_properties_f64() {
    properties::<f64>();
}

#[test]
fn route_p_properties_f32() {
    properties::<f32>();
}

fn boundaries<T: Float>() {
    // Given shapes on either side of the series switch at -1, the result
    // approaches the reversed exponential's L-kurtosis, equal to 1/6.
    let tolerance = T::from_f64(64.0) * T::EPSILON;
    for shape in [-T::ONE - T::EPSILON, -T::ONE, -T::ONE + T::EPSILON] {
        let actual = gev_l_kurtosis(shape).unwrap();
        assert!((actual - T::ONE / T::from_f64(6.0)).abs() <= tolerance);
    }
    for function in [gev_l_kurtosis::<T>, gpd_l_kurtosis::<T>] {
        // Given small shapes of both signs, retain continuity at zero.
        let zero = function(T::ZERO).unwrap();
        for shape in [-T::EPSILON, T::EPSILON] {
            assert!((function(shape).unwrap() - zero).abs() <= tolerance);
        }
        // Given a shape just inside the existence boundary, return a finite
        // ratio tending to one; at and above it, preserve NoValue.
        let inside = T::ONE - T::EPSILON;
        assert!((function(inside).unwrap() - T::ONE).abs() <= tolerance);
        for shape in [T::ONE, T::ONE + T::EPSILON] {
            assert!(matches!(function(shape), Err(Error::NoValue { .. })));
        }
        for shape in [T::NAN, T::INFINITY, -T::INFINITY] {
            assert!(matches!(
                function(shape),
                Err(Error::InvalidInput { name: "shape", .. })
            ));
        }
    }
}

#[test]
fn route_p_boundaries_f64() {
    boundaries::<f64>();
}

#[test]
fn route_p_boundaries_f32() {
    boundaries::<f32>();
}
