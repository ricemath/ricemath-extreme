//! Replay and independent properties of the GEV maximum likelihood fit.
mod common;
use common::Out;
use ricemath_extreme::gev::gev_ln_pdf;
use ricemath_extreme::gev_mle::gev_fit_mle;
use ricemath_extreme::pwm_fit::gev_fit_pwm;
use ricemath_extreme::{Error, Params};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("gev_fit_mle", |d, _| gev_fit_mle(d).map(Out::from));
    assert_eq!(r.counts(), (33, 9));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("gev_fit_mle", |d, _| gev_fit_mle(d).map(Out::from));
    assert_eq!(r.counts(), (33, 9));
}

fn likelihood(data: &[f64], p: Params<f64>) -> Result<f64, Error> {
    data.iter().try_fold(0.0, |sum, &x| {
        gev_ln_pdf(x, p.loc, p.scale, p.shape).map(|v| sum + v)
    })
}

fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 1e-10 * a.abs().max(b.abs()).max(1e-10),
        "{a} != {b}"
    );
}

#[test]
fn order_affine_and_likelihood() -> Result<(), Error> {
    for (name, data) in common::samples()
        .iter()
        .filter(|(n, _)| n.starts_with("gev_"))
    {
        let fit = gev_fit_mle(data).unwrap_or_else(|e| panic!("{name}: original: {e:?}"));
        let reversed: Vec<_> = data.iter().rev().copied().collect();
        let other = gev_fit_mle(&reversed).unwrap_or_else(|e| panic!("{name}: reversed: {e:?}"));
        close(fit.loc, other.loc);
        close(fit.scale, other.scale);
        assert!((fit.shape - other.shape).abs() < 1e-10, "{name}");
        for (shift, scale) in [(100.0, 1.0), (0.0, 3.0), (100.0, 3.0)] {
            let moved: Vec<_> = data.iter().map(|x| shift + scale * x).collect();
            let result = gev_fit_mle(&moved)
                .unwrap_or_else(|e| panic!("{name}: shift={shift}, scale={scale}: {e:?}"));
            close(result.loc, shift + scale * fit.loc);
            close(result.scale, scale * fit.scale);
            assert!(
                (result.shape - fit.shape).abs() < 1e-10,
                "{name}: shift={shift} scale={scale} fit={fit:?} result={result:?}"
            );
        }
        assert!(
            likelihood(data, fit)? >= likelihood(data, gev_fit_pwm(data)?)?,
            "{name}"
        );
        // A central difference of the public density independently checks the score.
        for coordinate in 0..3 {
            let step = 1e-5 * if coordinate == 0 { fit.scale } else { 1.0 };
            let perturb = |sign: f64| {
                let mut p = fit;
                match coordinate {
                    0 => p.loc += sign * step,
                    1 => p.scale *= (sign * step).exp(),
                    _ => p.shape += sign * step,
                }
                likelihood(data, p)
            };
            let score = (perturb(1.0)? - perturb(-1.0)?) / (2.0 * step);
            assert!(
                score.abs() * if coordinate == 0 { fit.scale } else { 1.0 } < 1e-5,
                "{name}: {score}"
            );
        }
    }
    Ok(())
}

#[test]
fn invalid_and_constant_data() {
    for data in [
        &[][..],
        &[1.0, 2.0],
        &[1.0, f64::NAN, 3.0],
        &[1.0, 2.0, f64::INFINITY],
    ] {
        assert!(matches!(
            gev_fit_mle(data),
            Err(Error::InvalidInput { name: "data", .. })
        ));
    }
    assert!(matches!(
        gev_fit_mle(&[2.0_f64; 4]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn bounded_dense_samples_converge_after_affine_changes() {
    // Given the three failing oracle samples, when shifted or scaled, then fits converge.
    let samples = common::samples();
    for name in ["gev_b_dense2", "gev_b_dense5", "gev_b_dense9"] {
        let data = samples.get(name).expect("generated regression sample");
        let fit = gev_fit_mle(data).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        for (shift, scale) in [(100.0, 1.0), (0.0, 3.0), (100.0, 3.0)] {
            let moved: Vec<_> = data.iter().map(|x| shift + scale * x).collect();
            let result = gev_fit_mle(&moved)
                .unwrap_or_else(|e| panic!("{name}: shift={shift}, scale={scale}: {e:?}"));
            close(result.loc, shift + scale * fit.loc);
            close(result.scale, scale * fit.scale);
            assert!(
                (result.shape - fit.shape).abs() < 1e-10,
                "{name}: shift={shift} scale={scale} fit={fit:?} result={result:?}"
            );
        }
    }
}
