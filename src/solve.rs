//! The private bracketing root solver of the PWM fit.
//!
//! `solve_monotone` finds `f(x) = target` on a bracket where `f` is monotonic, by the
//! Illinois rule with a bisection step. The rule is the one in the module doc of
//! [`crate::pwm_fit`].
use crate::error::{Error, no_value};
use crate::float::Float;
const MAX_STEPS: u16 = 200;
#[derive(Clone, Copy, Debug)]
struct Bracket<T> {
    lo: T,
    hi: T,
    flo: T,
    fhi: T,
    w_lo: T,
    w_hi: T,
    last: Option<bool>,
}
fn opposite<T: Float>(a: T, b: T) -> bool {
    (a < T::ZERO && b > T::ZERO) || (a > T::ZERO && b < T::ZERO)
}
fn width_met<T: Float>(lo: T, hi: T) -> bool {
    let scale = lo.abs().max(hi.abs()).max(T::from_f64(1e-300));
    hi - lo <= T::TWO * T::EPSILON * scale
}
fn candidate<T: Float>(b: &Bracket<T>, target: T, step: u16, older: T) -> T {
    let width = b.hi - b.lo;
    let glo = b.w_lo * (b.flo - target);
    let ghi = b.w_hi * (b.fhi - target);
    let frac = -glo / (ghi - glo);
    let illinois = b.lo + (b.hi - b.lo) * frac;
    let outside = !(illinois > b.lo && illinois < b.hi);
    let slow = step >= 2 && width > older * T::HALF;
    if outside || slow {
        b.lo + width * T::HALF
    } else {
        illinois
    }
}
fn move_end<T: Float>(b: &mut Bracket<T>, x: T, fx: T, target: T) {
    let hi_moves = opposite(b.flo - target, fx - target);
    if hi_moves {
        b.hi = x;
        b.fhi = fx;
        b.w_hi = if b.last == Some(true) {
            b.w_hi * T::HALF
        } else {
            T::ONE
        };
        b.last = Some(true);
    } else {
        b.lo = x;
        b.flo = fx;
        b.w_lo = if b.last == Some(false) {
            b.w_lo * T::HALF
        } else {
            T::ONE
        };
        b.last = Some(false);
    }
}
/// Solve `f(x) = target` on a monotonic bracket, including its ends.
pub(crate) fn solve_monotone<T: Float, F: Fn(T) -> T>(
    f: F,
    lo: T,
    hi: T,
    target: T,
) -> Result<T, Error> {
    let flo = f(lo);
    let fhi = f(hi);
    if flo == target {
        return Ok(lo);
    }
    if fhi == target {
        return Ok(hi);
    }
    if !opposite(flo - target, fhi - target) {
        return Err(no_value(
            "the target is not between the values at the ends of the bracket",
        ));
    }
    let mut bracket = Bracket {
        lo,
        hi,
        flo,
        fhi,
        w_lo: T::ONE,
        w_hi: T::ONE,
        last: None,
    };
    let mut older = hi - lo;
    let mut past = hi - lo;
    let mut step = 0u16;
    while step < MAX_STEPS {
        if width_met(bracket.lo, bracket.hi) {
            return Ok(
                if (bracket.flo - target).abs() <= (bracket.fhi - target).abs() {
                    bracket.lo
                } else {
                    bracket.hi
                },
            );
        }
        let width = bracket.hi - bracket.lo;
        let x = candidate(&bracket, target, step, older);
        let fx = f(x);
        if fx == target {
            return Ok(x);
        }
        move_end(&mut bracket, x, fx, target);
        older = past;
        past = width;
        step += 1;
    }
    Err(Error::NoConvergence {
        reason: "the monotone solve did not stop within 200 steps",
    })
}
#[cfg(test)]
mod tests {
    use super::solve_monotone;
    use crate::error::Error;
    use crate::float::Float;
    fn check_roots(f: impl Fn(f64) -> f64, lo: f64, hi: f64, root: f64, outside: f64) {
        let found = solve_monotone(&f, lo, hi, f(root)).unwrap();
        assert!(Float::abs(found - root) <= 16.0 * f64::EPSILON);
        let end = solve_monotone(&f, lo, hi, f(lo)).unwrap();
        assert_eq!(end.to_bits(), lo.to_bits());
        assert!(matches!(
            solve_monotone(f, lo, hi, outside),
            Err(Error::NoValue { .. })
        ));
    }
    use core::cell::RefCell;
    type Case = (fn(f64) -> f64, f64, f64, f64, f64, usize);
    fn trace(f: impl Fn(f64) -> f64, lo: f64, hi: f64, target: f64) -> (Seen, Result<f64, Error>) {
        let seen = RefCell::new(Seen {
            xs: [0.0; 64],
            n: 0,
        });
        let res = solve_monotone(
            |x| {
                let mut s = seen.borrow_mut();
                let n = s.n;
                s.xs[n] = x;
                s.n = n + 1;
                f(x)
            },
            lo,
            hi,
            target,
        );
        (seen.into_inner(), res)
    }
    #[derive(PartialEq, Debug)]
    struct Seen {
        xs: [f64; 64],
        n: usize,
    }
    impl Seen {
        fn len(&self) -> usize {
            self.n
        }
    }
    impl core::ops::Index<usize> for Seen {
        type Output = f64;
        fn index(&self, i: usize) -> &f64 {
            &self.xs[i]
        }
    }
    #[test]
    fn linear_function_lands_on_the_root_at_the_first_step() {
        let (seen, res) = trace(|x| 3.0 * x, 0.0, 10.0, 6.0);
        assert_eq!(res.unwrap().to_bits(), 2.0_f64.to_bits());
        assert_eq!(seen.len(), 3);
        assert_eq!(seen[2].to_bits(), 2.0_f64.to_bits());
        let (seen, res) = trace(|x| 2.0 * x + 1.0, -3.0, 5.0, 3.0);
        assert_eq!(res.unwrap().to_bits(), 1.0_f64.to_bits());
        assert_eq!(seen.len(), 3);
        let (seen, res) = trace(|x| -(2.0 * x + 1.0), -3.0, 5.0, -3.0);
        assert_eq!(res.unwrap().to_bits(), 1.0_f64.to_bits());
        assert_eq!(seen.len(), 3);
    }
    #[test]
    fn evaluation_counts_and_exact_roots_of_curved_functions() {
        let cases: [Case; 4] = [
            (|x| x * x * x, -2.0, 4.0, 8.0, 2.0, 34),
            (|x| -(x * x * x), -2.0, 4.0, -8.0, 2.0, 34),
            (|x| Float::powf(x, 9.0), 0.0, 2.0, 1.0, 1.0, 24),
            (|x| -Float::exp(x), 0.5, 2.0, -core::f64::consts::E, 1.0, 30),
        ];
        for (f, lo, hi, target, root, count) in cases {
            let (seen, res) = trace(f, lo, hi, target);
            assert!(Float::abs(res.unwrap() - root) <= 2.0 * f64::EPSILON);
            assert_eq!(seen.len(), count);
            assert_eq!(seen[0].to_bits(), lo.to_bits());
            assert_eq!(seen[1].to_bits(), hi.to_bits());
        }
        let (up, _) = trace(|x| x * x * x, -2.0, 4.0, 8.0);
        let (down, _) = trace(|x| -(x * x * x), -2.0, 4.0, -8.0);
        assert_eq!(up, down);
    }
    #[test]
    fn right_end_decreasing_and_outside_targets() {
        let (seen, res) = trace(|x| x * x * x, -2.0, 4.0, 64.0);
        assert_eq!(res.unwrap().to_bits(), 4.0_f64.to_bits());
        assert_eq!(seen.len(), 2);
        let (seen, res) = trace(|x| -x, 1.0, 3.0, -3.0);
        assert_eq!(res.unwrap().to_bits(), 3.0_f64.to_bits());
        assert_eq!(seen.len(), 2);
        for target in [-100.0, 100.0] {
            assert!(matches!(
                trace(|x| x * x * x, -2.0, 4.0, target).1,
                Err(Error::NoValue { .. })
            ));
            assert!(matches!(
                trace(|x| -(x * x * x), -2.0, 4.0, target).1,
                Err(Error::NoValue { .. })
            ));
        }
    }
    #[test]
    fn stop_width_follows_the_size_of_the_ends() {
        let small = trace(|x| x * x * x, 5e-4, 2e-3, 1e-9).1.unwrap();
        assert!(Float::abs(small - 1e-3) <= 16.0 * f64::EPSILON * 1e-3);
        let big = trace(|x| x * x * x, 5e5, 2e6, 1e18).1.unwrap();
        assert!(Float::abs(big - 1e6) <= 16.0 * f64::EPSILON * 1e6);
    }
    #[test]
    fn root_end_and_no_root_on_cube_and_exp() {
        check_roots(|x| x * x * x, -2.0, 4.0, 2.0, 100.0);
        check_roots(Float::exp, 0.5, 2.0, 1.0, 0.1);
        let end = solve_monotone(|x: f32| x * x * x, -2.0, 3.0, -8.0).unwrap();
        assert_eq!(end.to_bits(), (-2.0_f32).to_bits());
    }
    #[test]
    fn zero_has_no_opposite_sign() {
        // Given either signed zero, when compared with either sign, then neither is opposite.
        for zero in [0.0_f64, -0.0] {
            for other in [-1.0, 1.0] {
                assert!(!super::opposite(zero, other));
                assert!(!super::opposite(other, zero));
            }
        }
    }

    #[test]
    fn interpolation_rejects_ends_and_bisects_only_when_slow() {
        // Given an endpoint interpolation or slow progress, when choosing, then use the midpoint.
        let mut b = super::Bracket {
            lo: 2.0_f64,
            hi: 6.0,
            flo: 0.0,
            fhi: 4.0,
            w_lo: 1.0,
            w_hi: 1.0,
            last: None,
        };
        for target in [0.0, 4.0, -1.0, 5.0] {
            assert_eq!(
                super::candidate(&b, target, 0, 8.0).to_bits(),
                4.0_f64.to_bits()
            );
        }
        b.fhi = 8.0;
        // Equality with half the old width still permits the interior Illinois point (3).
        assert_eq!(
            super::candidate(&b, 2.0, 2, 8.0).to_bits(),
            3.0_f64.to_bits()
        );
        assert_eq!(
            super::candidate(&b, 2.0, 2, 7.0).to_bits(),
            4.0_f64.to_bits()
        );
    }

    #[test]
    fn repeated_upper_moves_halve_the_weight() {
        // Given repeated upper replacements, when moving the end, then its weight halves each time.
        let mut b = super::Bracket {
            lo: 0.0_f64,
            hi: 8.0,
            flo: -1.0,
            fhi: 8.0,
            w_lo: 1.0,
            w_hi: 1.0,
            last: None,
        };
        for (x, weight) in [(4.0, 1.0_f64), (2.0, 0.5), (1.0, 0.25)] {
            super::move_end(&mut b, x, 1.0, 0.0);
            assert_eq!(b.w_hi.to_bits(), weight.to_bits());
            assert_eq!(b.hi.to_bits(), x.to_bits());
        }
    }

    #[test]
    fn narrow_bracket_selects_smallest_residual_with_lower_ties() {
        // Given adjacent ends, when stopping before interpolation, then choose the closer value.
        let lo = 1.0_f64;
        let hi = f64::from_bits(lo.to_bits() + 1);
        for target in [10.0, -10.0, 0.5] {
            for (left, right, expected) in [(1.0, 2.0, lo), (2.0, 1.0, hi), (1.0, 1.0, lo)] {
                let (seen, result) = trace(
                    |x| {
                        if x.to_bits() == lo.to_bits() {
                            target - left
                        } else {
                            target + right
                        }
                    },
                    lo,
                    hi,
                    target,
                );
                assert_eq!(result.unwrap().to_bits(), expected.to_bits());
                assert_eq!(seen.len(), 2);
            }
        }
    }

    #[test]
    fn exhausted_iteration_budget_has_exact_evaluation_count() {
        // Given a jump without a root across a huge bracket, then stop after 200 trial evaluations.
        let count = core::cell::Cell::new(0_u16);
        let result = solve_monotone(
            |x: f64| {
                count.set(count.get() + 1);
                if x < 1.0 { -1.0 } else { 1.0 }
            },
            0.0,
            1e300,
            0.0,
        );
        assert!(matches!(result, Err(Error::NoConvergence { .. })));
        assert_eq!(count.get(), 202);
    }
}
