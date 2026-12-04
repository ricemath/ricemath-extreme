# Perl binding

## Status

The Perl dist `Math::RiceMath::Extreme` lives in `perl/`. It is not on CPAN and is not published.
Use it from a checkout with `perl -I perl/lib`.

## Why this route

The module calls the C library of `capi/` (see [c-api.md](c-api.md)) through FFI::Platypus.
Perl then gets the bits of the Rust result, with no second implementation of the maths.
Every function has a double precision name and a single precision name with the suffix `_f32`.

## Setup

1. Build the C library: `cargo build --release -p ricemath-extreme-capi`.
2. Install FFI::Platypus 2.00 or newer (and Test2::V0 for the tests).
3. Set `RICEMATH_EXTREME_LIB` to the path of `libricemath_extreme_capi.so`, or keep the library
   in `target/release/` of the checkout.

## API

Arguments follow the Rust order. `data` is an array reference. `cov` is a 3 by 3 array reference.
Sample L-moments, PWM fits and tail estimators need ascending data.
Result kinds: a number; `params` is a hash with `loc`, `scale`, `shape`; `lmoments` is a hash
with `l1`, `l2`, `l3`, `t3`; `gradient` is an array of 3 numbers; `count` is a nonnegative
integer; `[a, b]` is an array reference.

| Function | Arguments | Result |
|---|---|---|
| `gev_pdf`, `gev_pdf_f32` | x, loc, scale, shape | number |
| `gev_ln_pdf`, `gev_ln_pdf_f32` | x, loc, scale, shape | number |
| `gev_cdf`, `gev_cdf_f32` | x, loc, scale, shape | number |
| `gev_sf`, `gev_sf_f32` | x, loc, scale, shape | number |
| `gev_quantile`, `gev_quantile_f32` | p, loc, scale, shape | number |
| `gpd_pdf`, `gpd_pdf_f32` | x, loc, scale, shape | number |
| `gpd_ln_pdf`, `gpd_ln_pdf_f32` | x, loc, scale, shape | number |
| `gpd_cdf`, `gpd_cdf_f32` | x, loc, scale, shape | number |
| `gpd_sf`, `gpd_sf_f32` | x, loc, scale, shape | number |
| `gpd_quantile`, `gpd_quantile_f32` | p, loc, scale, shape | number |
| `gev_log_likelihood`, `gev_log_likelihood_f32` | data, loc, scale, shape | number |
| `gpd_log_likelihood`, `gpd_log_likelihood_f32` | data, threshold, scale, shape | number |
| `gev_r_largest_log_likelihood`, `gev_r_largest_log_likelihood_f32` | data, r, loc, scale, shape | number |
| `point_process_log_likelihood`, `point_process_log_likelihood_f32` | data, threshold, blocks, loc, scale, shape | number |
| `gev_score`, `gev_score_f32` | data, loc, scale, shape | [loc, scale, shape] |
| `gev_observed_information`, `gev_observed_information_f32` | data, loc, scale, shape | 3 by 3 rows |
| `gpd_score`, `gpd_score_f32` | data, threshold, scale, shape | [scale, shape] |
| `gpd_observed_information`, `gpd_observed_information_f32` | data, threshold, scale, shape | 2 by 2 rows |
| `gpd_fit_mle`, `gpd_fit_mle_f32` | data, threshold | params |
| `gpd_profile_log_likelihood`, `gpd_profile_log_likelihood_f32` | data, threshold, shape | [scale, log_likelihood] |
| `gpd_shape_profile_interval`, `gpd_shape_profile_interval_f32` | data, threshold, critical | [lower, upper] |
| `gev_mean`, `gev_mean_f32` | loc, scale, shape | number |
| `gev_variance`, `gev_variance_f32` | loc, scale, shape | number |
| `gpd_mean`, `gpd_mean_f32` | loc, scale, shape | number |
| `gpd_variance`, `gpd_variance_f32` | loc, scale, shape | number |
| `gev_l_moments`, `gev_l_moments_f32` | loc, scale, shape | lmoments |
| `gpd_l_moments`, `gpd_l_moments_f32` | loc, scale, shape | lmoments |
| `gev_l_kurtosis`, `gev_l_kurtosis_f32` | shape | number |
| `gpd_l_kurtosis`, `gpd_l_kurtosis_f32` | shape | number |
| `gev_return_level`, `gev_return_level_f32` | period, loc, scale, shape | number |
| `gpd_return_level`, `gpd_return_level_f32` | period, rate, threshold, scale, shape | number |
| `gev_return_level_gradient`, `gev_return_level_gradient_f32` | period, loc, scale, shape | gradient |
| `gev_return_level_variance`, `gev_return_level_variance_f32` | period, loc, scale, shape, cov | number |
| `gpd_return_level_gradient`, `gpd_return_level_gradient_f32` | period, rate, threshold, scale, shape | gradient |
| `gpd_return_level_variance`, `gpd_return_level_variance_f32` | period, rate, threshold, scale, shape, cov | number |
| `gev_return_period`, `gev_return_period_f32` | level, loc, scale, shape | number |
| `gpd_return_period`, `gpd_return_period_f32` | level, rate, threshold, scale, shape | number |
| `gev_return_level_interval`, `gev_return_level_interval_f32` | period, loc, scale, shape, cov, z | [lower, upper] |
| `gpd_return_level_interval`, `gpd_return_level_interval_f32` | period, rate, threshold, scale, shape, cov, z | [lower, upper] |
| `sample_l_moments`, `sample_l_moments_f32` | data | lmoments |
| `gev_fit_pwm`, `gev_fit_pwm_f32` | data | params |
| `gpd_fit_pwm`, `gpd_fit_pwm_f32` | data, threshold | params |
| `gev_fit_mle`, `gev_fit_mle_f32` | data | params |
| `runs_cluster_count`, `runs_cluster_count_f32` | data, threshold, run | count |
| `runs_extremal_index`, `runs_extremal_index_f32` | data, threshold, run | number |
| `intervals_extremal_index`, `intervals_extremal_index_f32` | data, threshold | number |
| `mean_excess`, `mean_excess_f32` | data, threshold | number |
| `gpd_mean_excess`, `gpd_mean_excess_f32` | level, threshold, scale, shape | number |
| `hill_estimator`, `hill_estimator_f32` | data, k | number |
| `moment_estimator`, `moment_estimator_f32` | data, k | number |
| `pickands_estimator`, `pickands_estimator_f32` | data, k | number |

## Errors

A nonzero C code throws an object of a subclass of `Math::RiceMath::Extreme::Error`:
`InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`.
Catch it with `eval` and test it with `->isa`. The object stringifies to its reason and has the
accessors `status`, `kind`, `kind_name`, `field`, `reason` and `position`.
A missing library throws `Math::RiceMath::Extreme::Error::LibraryNotFound`.

## Lint and tests

The gate runs these steps for `perl/`:

- `perl -c` on every Perl file, and `podchecker` on every module;
- `perlcritic --profile perl/.perlcriticrc` at severity 3;
- `perltidy` with `perl/.perltidyrc` shows no change;
- `prove -I perl/lib -r perl/t`, with `RICEMATH_EXTREME_LIB` set to the built library.

A policy may be switched off on one line only with a reason:

```text
## no critic (Policy::Name) -- reason
```

The test `perl/t/20-docs.t` keeps the example below equal to this document.
The test `perl/t/21-dist.t` runs `perl Makefile.PL`, `make distcheck` and `make dist` in a
temporary copy of `perl/`.

## Example

The script `perl/examples/example.pl`:

```perl
package main;
use strict;
use warnings;
use Math::RiceMath::Extreme qw(gev_cdf gpd_quantile gev_l_moments mean_excess gev_pdf);

# Four typical calls, then one error caught with eval and isa.
printf "gev_cdf(0, 0, 1, 0) = %.6f\n", gev_cdf( 0, 0, 1, 0 );

printf "gpd_quantile(0.5, 0, 1, 0) = %.6f\n", gpd_quantile( 0.5, 0, 1, 0 );

my $moments = gev_l_moments( 0, 1, 0 );
printf "gev_l_moments(0, 1, 0): l1=%.6f l2=%.6f t3=%.6f\n", @{$moments}{qw(l1 l2 t3)};

printf "mean_excess([1..5], 2) = %.6f\n", mean_excess( [ 1 .. 5 ], 2 );

my $ok = eval { gev_pdf( 0, 0, -1, 0 ); 1 };

my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Extreme::Error') ) {
    print "caught: ", $error->kind_name, "\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
gev_cdf(0, 0, 1, 0) = 0.367879
gpd_quantile(0.5, 0, 1, 0) = 0.693147
gev_l_moments(0, 1, 0): l1=0.577216 l2=0.693147 t3=0.169925
mean_excess([1..5], 2) = 2.000000
caught: invalid_input
```
