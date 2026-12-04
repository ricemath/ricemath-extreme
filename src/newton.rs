//! The private Newton maximizer of the maximum likelihood fits.
//!
//! The step and stopping rules are specified in `src/gpd_mle.rs`.

use crate::{Error, Float};

/// Solve `H d = -g` by partial pivoting on private copies.
fn direction<T: Float, const N: usize>(mut h: [[T; N]; N], g: [T; N]) -> Option<[T; N]> {
    let mut b = g.map(|v| -v);
    for k in 0..N {
        let mut pivot = k;
        let mut largest = T::ZERO;
        for (i, row) in h.iter().enumerate().skip(k) {
            let a = row.get(k)?.abs();
            if a > largest {
                largest = a;
                pivot = i;
            }
        }
        if largest == T::ZERO || !largest.is_finite() {
            return None;
        }
        h.swap(k, pivot);
        b.swap(k, pivot);
        let row = *h.get(k)?;
        let rhs = *b.get(k)?;
        for (r, v) in h.iter_mut().zip(b.iter_mut()).skip(k + 1) {
            let factor = *r.get(k)? / *row.get(k)?;
            for (a, p) in r.iter_mut().zip(row).skip(k) {
                *a = *a - factor * p;
            }
            *v = *v - factor * rhs;
        }
    }
    let mut d = [T::ZERO; N];
    for (i, row) in h.iter().enumerate().rev() {
        let sum = row
            .iter()
            .zip(d)
            .skip(i + 1)
            .fold(T::ZERO, |s, (a, v)| s + *a * v);
        let v = (*b.get(i)? - sum) / *row.get(i)?;
        if !v.is_finite() {
            return None;
        }
        *d.get_mut(i)? = v;
    }
    Some(d)
}

/// Maximize a smooth function with damped Newton steps and a gradient fallback.
pub(crate) fn newton_max<T: Float, const N: usize, F>(
    eval: F,
    start: [T; N],
    weights: [T; N],
) -> Result<[T; N], Error>
where
    F: Fn(&[T; N]) -> Option<(T, [T; N], [[T; N]; N])>,
{
    let mut theta = start;
    let mut current = eval(&theta).ok_or(Error::NoValue {
        reason: "start outside parameter space",
    })?;
    let mut previous_size = T::INFINITY;
    let mut consecutive = 0;
    for _ in 0..100 {
        let (_, g, h) = current;
        let proposed = direction(h, g)
            .filter(|d| d.iter().zip(g).fold(T::ZERO, |s, (a, b)| s + *a * b) > T::ZERO);
        let is_newton = proposed.is_some();
        let norm = g.iter().fold(T::ZERO, |s, v| s + *v * *v).sqrt();
        let mut d = proposed.unwrap_or_else(|| g.map(|v| v / (T::ONE + norm)));
        let slack = T::from_f64(8.0) * T::EPSILON * (T::ONE + current.0.abs());
        let mut accepted = None;
        for halves in 0..=60 {
            let mut next = theta;
            for (v, step) in next.iter_mut().zip(d) {
                *v = *v + step;
            }
            if let Some(result) =
                eval(&next).filter(|r| r.0.is_finite() && r.0 >= current.0 - slack)
            {
                accepted = Some((next, result, halves == 0));
                break;
            }
            d = d.map(|v| v * T::HALF);
        }
        let (next, result, full) = accepted.ok_or(Error::NoConvergence {
            reason: "no acceptable Newton step",
        })?;
        let size = d
            .iter()
            .zip(weights)
            .zip(theta)
            .fold(T::ZERO, |s, ((v, w), t)| {
                s.max(v.abs() / (w * T::ONE.max(t.abs())))
            });
        consecutive = if is_newton && full {
            consecutive + 1
        } else {
            0
        };
        if size <= T::from_f64(4.0) * T::EPSILON
            || (consecutive >= 4 && size >= T::HALF * previous_size)
        {
            return Ok(next);
        }
        previous_size = size;
        theta = next;
        current = result;
    }
    Err(Error::NoConvergence {
        reason: "Newton iteration limit",
    })
}

#[cfg(test)]
mod tests {
    use super::{direction, newton_max};
    use crate::{Error, Float};

    #[test]
    fn tied_pivot_keeps_first_row() {
        // Both rows have equal pivot magnitude; the chosen row fixes zero signs.
        let result = direction([[1.0_f64, 0.0], [1.0, 1.0]], [0.0; 2]).unwrap();
        assert_eq!(result.map(f64::to_bits), [(-0.0_f64).to_bits(), 0]);
    }

    #[test]
    fn nonfinite_pivot_is_rejected() {
        assert_eq!(direction([[f64::INFINITY]], [1.0]), None);
    }

    #[test]
    fn back_substitution_uses_all_off_diagonal_terms() {
        // The exact solution of this triangular system is (1, 2, 3).
        let result = direction(
            [[2.0_f64, 1.0, 1.0], [0.0, 2.0, 1.0], [0.0, 0.0, 2.0]],
            [-7.0, -7.0, -6.0],
        )
        .unwrap();
        assert_eq!(
            result.map(f64::to_bits),
            [1.0_f64, 2.0, 3.0].map(f64::to_bits)
        );
    }

    #[test]
    fn zero_slope_uses_gradient_fallback() {
        let calls = core::cell::Cell::new(0);
        let result = newton_max(
            |_| {
                calls.set(calls.get() + 1);
                Some((0.0_f64, [0.0], [[-1.0]]))
            },
            [-0.0],
            [1.0],
        )
        .unwrap();
        assert_eq!(result.map(f64::to_bits), [0]);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn singular_gradient_step_has_unit_offset_in_norm() {
        let calls = core::cell::Cell::new(0);
        let result = newton_max(
            |p: &[f64; 1]| {
                calls.set(calls.get() + 1);
                let [x] = *p;
                // A quadratic with an unavailable Hessian exercises the fallback.
                Some((-(x - 0.5) * (x - 0.5), [1.0 - 2.0 * x], [[0.0]]))
            },
            [0.0],
            [1.0],
        )
        .unwrap();
        assert_eq!(result.map(f64::to_bits), [0.5_f64.to_bits()]);
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn zero_objective_still_has_roundoff_slack() {
        let calls = core::cell::Cell::new(0);
        let result = newton_max(
            |p: &[f64; 1]| {
                calls.set(calls.get() + 1);
                // Script the evaluator at the start and at the proposed step:
                // a decrease of four epsilons is within the eight-epsilon slack.
                match *p {
                    [0.0] => Some((0.0, [1.0], [[-1.0]])),
                    [1.0] => Some((-4.0 * f64::EPSILON, [0.0], [[-1.0]])),
                    _ => None,
                }
            },
            [0.0],
            [1.0],
        )
        .unwrap();
        assert_eq!(result.map(f64::to_bits), [1.0_f64.to_bits()]);
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn quadratic_one_step() -> Result<(), Error> {
        let eval = |p: &[f64; 2]| {
            let [x, y] = *p;
            Some((
                -x * x - y * y,
                [-2.0 * x, -2.0 * y],
                [[-2.0, 0.0], [0.0, -2.0]],
            ))
        };
        let calls = core::cell::Cell::new(0);
        let result = newton_max(
            |p| {
                calls.set(calls.get() + 1);
                eval(p)
            },
            [f64::EPSILON, -f64::EPSILON],
            [1.0; 2],
        )?;
        assert_eq!(result.map(f64::to_bits), [0; 2]);
        assert_eq!(calls.get(), 2);
        Ok(())
    }

    #[test]
    fn flat_quartic() -> Result<(), Error> {
        let eval = |p: &[f64; 2]| {
            let [x, y] = *p;
            Some((
                -x * x * x * x - (y - 1.0) * (y - 1.0),
                [-4.0 * x * x * x, -2.0 * (y - 1.0)],
                [[-12.0 * x * x, 0.0], [0.0, -2.0]],
            ))
        };
        let [x, y] = newton_max(eval, [1.0, 0.0], [1.0; 2])?;
        // The specified four-step rule also stops a quartic's 2/3 contraction.
        let expected = (2.0 / 3.0) * (2.0 / 3.0) * (2.0 / 3.0) * (2.0 / 3.0);
        assert!(Float::abs(x - expected) < 16.0 * f64::EPSILON);
        assert!(Float::abs(y - 1.0) < 1e-12);
        Ok(())
    }

    #[test]
    fn singular_hessian_and_iteration_limit() -> Result<(), Error> {
        let eval = |p: &[f64; 2]| {
            let [_, y] = *p;
            Some((-0.5 * y * y, [0.0, -y], [[0.0; 2], [0.0, -1.0]]))
        };
        let [_, y] = newton_max(eval, [0.0, 1.0], [1.0; 2])?;
        assert!(Float::abs(y) < 1e-12);
        assert!(matches!(
            newton_max(|_: &[f64; 1]| Some((0.0, [1.0], [[0.0]])), [0.0], [1.0]),
            Err(Error::NoConvergence { .. })
        ));
        Ok(())
    }

    #[test]
    fn outside_start() {
        assert!(matches!(
            newton_max::<f32, 2, _>(|_| None, [0.0; 2], [1.0; 2]),
            Err(Error::NoValue { .. })
        ));
    }
}
