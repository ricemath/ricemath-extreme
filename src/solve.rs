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
    use std::cell::RefCell;
    fn trace(f: impl Fn(f64) -> f64, lo: f64, hi: f64, target: f64) -> (Vec<f64>, Result<f64, Error>) {
        let seen = RefCell::new(Vec::new());
        let res = solve_monotone(
            |x| {
                seen.borrow_mut().push(x);
                f(x)
            },
            lo,
            hi,
            target,
        );
        (seen.into_inner(), res)
    }
    #[test]
    fn probe() {
        let cases: [(&str, fn(f64) -> f64, f64, f64, f64); 7] = [
            ("cube", |x: f64| x * x * x, -2.0, 4.0, 8.0),
            ("ninth", |x: f64| x.powi(9), 0.0, 2.0, 1.0),
            ("negexp", |x: f64| -x.exp(), 0.5, 2.0, -std::f64::consts::E),
            ("lin", |x: f64| 3.0 * x, 0.0, 10.0, 6.0),
            ("negcube", |x: f64| -(x * x * x), -2.0, 4.0, -8.0),
            ("tiny", |x: f64| x * x * x, -1e-200, 3e-200, 0.0),
            ("lin2", |x: f64| 2.0 * x + 1.0, -3.0, 5.0, 3.0),
        ];
        for (name, f, lo, hi, t) in cases {
            let (seen, r) = trace(f, lo, hi, t);
            println!("PROBE {name} n={} res={:?} {:?}", seen.len(), r.map(|v| v.to_bits()), seen.iter().map(|v| v.to_bits() % 100000).collect::<Vec<_>>());
        }
    }
    #[test]
    fn root_end_and_no_root_on_cube_and_exp() {
        check_roots(|x| x * x * x, -2.0, 4.0, 2.0, 100.0);
        check_roots(Float::exp, 0.5, 2.0, 1.0, 0.1);
        let end = solve_monotone(|x: f32| x * x * x, -2.0, 3.0, -8.0).unwrap();
        assert_eq!(end.to_bits(), (-2.0_f32).to_bits());
    }
}
