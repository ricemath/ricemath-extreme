//! The private bracketing root solver of the PWM fit.
//!
//! `solve_monotone` finds `f(x) = target` on a bracket where `f` is monotonic, by the
//! Illinois rule with a bisection step. The rule is the one in the module doc of
//! [`crate::pwm_fit`].

use crate::error::{Error, no_value};
use crate::float::Float;

/// At most this many Illinois or bisection steps.
const MAX_STEPS: u16 = 200;

/// Which end of the bracket the previous step replaced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Lo,
    Hi,
}

/// One bracket: ends, function values, and the Illinois weights.
#[derive(Clone, Copy, Debug)]
struct Bracket<T> {
    lo: T,
    hi: T,
    flo: T,
    fhi: T,
    w_lo: T,
    w_hi: T,
    last: Option<Side>,
}

/// True when `a` and `b` are finite and have opposite signs.
fn opposite<T: Float>(a: T, b: T) -> bool {
    (a < T::ZERO && b > T::ZERO) || (a > T::ZERO && b < T::ZERO)
}

/// `hi - lo <= 2 EPSILON max(|lo|, |hi|, 1e-300)`.
fn width_met<T: Float>(lo: T, hi: T) -> bool {
    let scale = lo.abs().max(hi.abs()).max(T::from_f64(1e-300));
    hi - lo <= T::TWO * T::EPSILON * scale
}

/// False position with the Illinois weights, or the midpoint when that point is not
/// strictly inside or the bracket is wider than half of its width two steps before.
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

/// Move the end that keeps a sign change, and halve its weight on a second move in a row.
fn move_end<T: Float>(b: &mut Bracket<T>, x: T, fx: T, target: T) {
    let hi_moves = opposite(b.flo - target, fx - target);
    if hi_moves {
        b.hi = x;
        b.fhi = fx;
        b.w_hi = if b.last == Some(Side::Hi) {
            b.w_hi * T::HALF
        } else {
            T::ONE
        };
        b.last = Some(Side::Hi);
    } else {
        b.lo = x;
        b.flo = fx;
        b.w_lo = if b.last == Some(Side::Lo) {
            b.w_lo * T::HALF
        } else {
            T::ONE
        };
        b.last = Some(Side::Lo);
    }
}

/// Solve `f(x) = target` on a monotonic bracket, including its ends.
/// Uses at most 200 Illinois steps with bisection on slow or invalid steps.
/// Stops at equality or width <= 2 EPSILON max(|lo|, |hi|, 1e-300).
/// Returns the nearer end at the width bound; errors on no root or exhaustion.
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

    fn cube(x: f64) -> f64 {
        x * x * x
    }

    #[test]
    fn root_end_and_no_root_on_cube_and_exp() {
        // Interior root of x^3 = 8 on a bracket that also holds the end x = -2.
        let root = solve_monotone(cube, -2.0, 4.0, 8.0).unwrap();
        assert!(Float::abs(root - 2.0) <= 16.0 * f64::EPSILON);
        let end = solve_monotone(cube, -2.0, 4.0, -8.0).unwrap();
        assert_eq!(end.to_bits(), (-2.0_f64).to_bits());
        assert!(matches!(
            solve_monotone(cube, -2.0, 2.0, 100.0),
            Err(Error::NoValue { .. })
        ));

        // Interior root of exp(x) = e, the left end exp(0.5), and no root of exp(x) = 0.1.
        let root = solve_monotone(|x: f64| Float::exp(x), 0.5, 2.0, Float::exp(1.0)).unwrap();
        assert!(Float::abs(root - 1.0) <= 16.0 * f64::EPSILON);
        let target = Float::exp(0.5_f64);
        let end = solve_monotone(|x: f64| Float::exp(x), 0.5, 2.0, target).unwrap();
        assert_eq!(end.to_bits(), 0.5_f64.to_bits());
        assert!(matches!(
            solve_monotone(|x: f64| Float::exp(x), 0.0, 1.0, 0.1),
            Err(Error::NoValue { .. })
        ));

        let end = solve_monotone(|x: f32| x * x * x, -2.0, 3.0, -8.0).unwrap();
        assert_eq!(end.to_bits(), (-2.0_f32).to_bits());
    }
}
