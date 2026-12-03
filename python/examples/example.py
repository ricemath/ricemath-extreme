"""Compute the C example through the Python bindings with the same output formats."""

import sys

import ricemath_extreme as rx

loc, scale, shape = 10.0, 2.0, 0.1
cov = ((0.04, 0, 0), (0, 0.02, 0), (0, 0, 0.01))
sample = (8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8)
level = rx.gev_quantile(0.99, loc, scale, shape)
sys.stdout.write(f"gev_quantile: {level:.15g}\n")
sys.stdout.write(f"gev_cdf: {rx.gev_cdf(level, loc, scale, shape):.15g}\n")
sys.stdout.write(f"gev_return_level: {rx.gev_return_level(100, loc, scale, shape):.15g}\n")
a, b, c = rx.gev_return_level_gradient(100, loc, scale, shape)
sys.stdout.write(f"gev_return_level_gradient: {a:.15g} {b:.15g} {c:.15g}\n")
sys.stdout.write(
    f"gev_return_level_variance: {rx.gev_return_level_variance(100, loc, scale, shape, cov):.15g}\n"
)
lm = rx.gev_l_moments(loc, scale, shape)
sys.stdout.write(f"gev_l_moments: {lm.l1:.15g} {lm.l2:.15g} {lm.l3:.15g} {lm.t3:.15g}\n")
lm = rx.sample_l_moments(sample)
sys.stdout.write(f"sample_l_moments: {lm.l1:.15g} {lm.l2:.15g} {lm.l3:.15g} {lm.t3:.15g}\n")
fit = rx.gev_fit_pwm(sample)
sys.stdout.write(f"gev_fit_pwm: {fit.loc:.15g} {fit.scale:.15g} {fit.shape:.15g}\n")
sys.stdout.write(f"mean_excess: {rx.mean_excess((1, 2, 3, 6), 2):.15g}\n")
sys.stdout.write(f"gev_quantile_f32: {rx.gev_quantile_f32(0.99, 10, 2, 0.1):.9g}\n")
try:
    rx.gev_mean(loc, scale, 1)
except rx.NoValueError as error:
    sys.stdout.write(
        f"gev_mean error: code={error.status} kind={error.kind} {error.kind_name}\n"
    )
try:
    rx.gev_cdf(level, loc, -1, shape)
except rx.InvalidInputError as error:
    sys.stdout.write(
        f"gev_cdf error: code={error.status} kind={error.kind} {error.kind_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n"
    )
