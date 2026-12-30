# Release notes

- The gate sets `RICEMATH_GATE` so the committed-output status test runs in its container.

This file lists what is new in each release, newest first.

- The GitHub check runs with corrected tool versions in the updated shared gate image.

- The `simd` feature on x86-64 now runs one AVX2 loop with direct slice loads. It is faster than the plain loop in the measured rows, except `gpd_variance_batch` for `f32`, which uses the scalar kernel. Results have the same bits. See `docs/benchmarks.md`.
- The Languages line now links the pages Kotlin, PHP, Swift and Visual Basic. Each page says that its package is in preparation.

## Shared measured-value types, not released yet (for release 0.2.0)

<!-- parts -->
- Rust API change: `uncertain::{Measured, Warning, WarningKind, Uncertain, Unavailable, Field}` are now the shared types of `ricemath-core`, re-exported at the same paths, and `uncertain::Fraction` is new. `Measured::new` gives the shared `num_core::measured::UncertainError`; it converts into `UncertainError` of this library with `?`. `WarningKind` has one more variant (it was and is `non_exhaustive`). Fields of `Measured` are read with `value()` and `std_dev()`. Every result, warning and error text stays the same. The package version does not change.

## C library names, not released yet

- The shared C library now names itself by its file name, not by a folder of the build machine: `libricemath_extreme_capi.so` on Linux and `@rpath/libricemath_extreme_capi.dylib` on macOS. A program linked with it on one Mac now starts on another Mac.

## Licence texts, not released yet

- NOTICE now carries the licence text of each crate that the compiled packages contain (the wheel, the npm package and the C archive). `tools/third_party_notices.py --write` builds the section and the gate checks it. The wheel, the npm package and the C archive carry NOTICE with LICENSE-MIT and LICENSE-APACHE. NOTICE says libm is MIT only.
- The source package is built by `tools/python/build_sdist.sh`, in the gate and in the release workflow. It moves the licence copies out of python/ for the build, so maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the root once, and puts the copies back afterwards.

## Guides, not released yet

- The platform tests (`release-ci.yml` and the package step of `tools/gate.sh`) package and test the crate with the local copy of ricemath-core in `vendor/generated/num-core`, because ricemath-core 0.1.3 is not on crates.io yet. Remove this when it is.
- New guide page "Use numbers with an uncertainty", a README section, and an **Uncertain form** line for each function in the function reference. Plain calls do not change.
- The GitHub gate workflow now runs for pushes to `main`, `dev-*` and `release/**`, for tags, and for pull requests. Pushes of `task/...` branches no longer start it.

## Tests, not released yet

- The committed-output test now shows the exit code and stderr of a failed `git` call. It prints a `NOT-RUN:` line with the reason when it is skipped, and `tools/gate.sh` fails on that line.

## C#, not released yet

- Each in-scope method has an overload with the same name that takes `Measured` inputs and returns an `UncertainResult` (value, standard deviation, gradient, warnings). Methods with the ending `Propagate` take spans and a correlation matrix. Plain calls do not change.

## Ada, not released yet

- The Ada gate now puts `$HOME/.local/opt/gnatcheck/gate-bin` on PATH when it exists, so gnatcheck runs instead of printing `SKIPPED: gnatcheck`. A gnatcheck exit code other than 0, or an unknown rule, makes the gate red. A missing AUnit, when gprbuild is found, is an error that names AUnit. The rule `Metrics_Cyclomatic_Complexity:20` is now spelled correctly, and `Newton_Max` and `Gev_Fit_Mle` use private helpers; results do not change.
- Added `Gev_Fit_Pwm` and `Gpd_Fit_Pwm` (package `Ricemath_Extreme.Pwm_Fit`), and `Gev_Fit_Mle` (package `Ricemath_Extreme.Gev_Mle`), with replay tests in `ada/tests/extreme_fit_tests.adb`.
- Added `Gev_Return_Level_Interval`, `Gev_Return_Level_Variance`, `Gpd_Profile_Log_Likelihood`, `Gpd_Return_Level_Interval`, `Gpd_Return_Level_Variance`, and `Gpd_Shape_Profile_Interval` to `Ricemath_Extreme` with replay tests.

## Excel, not released yet

- A `_U` form for each of the 25 functions that Excel already has and that `docs/uncertainty-scope.md` marks in scope, in the add-in and in the XLL. The arguments are the inputs, then one standard deviation for each. The result is a row of value, std_dev and note, one row for each output. Existing formulas do not change. `docs/excel.md` and `docs/excel-xll.md` have an Uncertainty section.

## R, not released yet

- Scalar arguments of the in-scope functions may be objects of the S3 class `uncertain`. Plain calls do not change. Near-limit results signal a `near_limit` warning; unavailable fields are `NA` with a printed reason.

## Python, not released yet

- A source package without a built C library and wheels for free-threaded Python 3.14t, built by `wheels.yml` as `extra-` artifacts; they are not on PyPI yet.

## Go, not released yet

- A `U` and a `Propagate` function for every function with an uncertainty form in the C header. A test in the gate fails when one is missing.

## Ada, not released yet

- Measured (uncertainty) forms for `Gev_L_Kurtosis`, `Gpd_L_Kurtosis`, `Gev_Return_Period`, `Gpd_Return_Period`, `Gev_L_Moments`, `Gpd_L_Moments`, `Gev_Return_Level_Gradient` and `Gpd_Return_Level_Gradient`. Every function with an uncertainty form in the C header now has one in Ada. The test `tests/ada_uncertainty_coverage.rs` in the gate checks this, and the generator check is in the gate. `docs/ada.md` has the new sections and an example.
- Seven new functions: `Gev_L_Kurtosis`, `Gpd_L_Kurtosis`, `Gev_Return_Level_Gradient`, `Gpd_Return_Level_Gradient`, `Hill_Estimator`, `Moment_Estimator` and `Pickands_Estimator`, with tests against the reference data and a section each on `docs/ada.md`.

## COBOL, not released yet

- The gate builds and runs every test and example of `cobol/`, and a missing `cobc` is an error. `cobol/README.md` is now a user page with the install steps, one example with its output, how to read an error and each function.
- New copybook `rmuncert.cpy` with a `-U` entry for 25 functions (all functions with a C `_propagate` form; a coverage test in `tests/cobol_uncertainty.rs` reads the header and fails on a missing entry) (measured inputs in plain order, deviations, correlation, gradient, output note and input names), a test program, an example `cobol/example/uncertain.cob` and a user page `cobol/README.md`. The calls are the C `_propagate` functions with arrays by reference. Plain calls and copybooks do not change.

## Fortran, not released yet

- Measured forms of 17 generic procedures (gev and gpd density, distribution, quantile, mean, variance, return level and mean excess), in f64 and f32. They take `measured(value, std_dev)` inputs, an optional `correlation=` matrix and an optional `gradient=`, and give a `measured_out` with note components and `note_text`. Plain calls do not change.

## C library, not released yet

- The C release adds archives for Windows on ARM64 and, for Linux and Windows on x86-64, archives for the levels x86-64-v3 and x86-64-v4 (10 archives in all). The normal archives stay baseline.
- New optional header `ricemath_extreme_uncertain.h` with the measured types `rm_measured`, `rm_measured_out`, `rm_measured_f32` and `rm_measured_out_f32`, the note encoding, `rm_extreme_note_text` and error kind 7 (`RM_EXTREME_INVALID_STD_DEV`). Callers must inspect `note`. The plain header has no change.
- New measured calls `rm_extreme_<name>_u`, `rm_extreme_<name>_f32_u`, `rm_extreme_<name>_propagate` and `rm_extreme_<name>_f32_propagate` for every function that accepts uncertain inputs. The plain calls have no change.

## Java, not released yet

- New `Measured` overloads of the 25 Java methods that accept uncertain inputs, such as `Extreme.gevPdf(Measured x, Measured loc, Measured scale, Measured shape)`. Each returns a `Propagation`. Each also has a form with a correlation matrix and a lower-level `...Propagate(double[] values, double[] stdDevs, double[][] correlation)` method that calls the C `_propagate` function. Plain calls are unchanged.

## JavaScript and TypeScript, not released yet

- The functions that accept uncertain inputs also accept `{ value, stdDev }` records mixed with plain numbers, in the same argument order. They return `value`, `stdDev`, `gradient`, `near_limit` and `unavailable`. Plain calls have no change.

## Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch`: `gpd_mean_batch`, `gpd_variance_batch` and `gpd_mean_excess_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the scalar function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`. The batch functions are in the Rust library only.
- No change to the other functions or their results.
The optional `simd` feature now uses NEON on ARM64 for the three GPD batch functions. Results have the same bits as the scalar functions. The gate requires the ARM64 Rust target, cross compiler and QEMU.

New module `batch`: `gpd_mean_batch`, `gpd_variance_batch` and `gpd_mean_excess_batch` take slices and write a slice of results. Each lane has the same bits as the scalar function. The batch functions are in the Rust library only.

## JavaScript and TypeScript 0.1.1 (2026-12-12)

First release of the npm package `@ricemath/extreme`. It runs the library as a WebAssembly module.

- Calls with `f64` and `f32` numbers.
- A checked example in `docs/wasm.md`.

## Python 0.1.1 (2026-12-11)

First release of the PyPI package `pyrmathextreme`.

- Calls with `f64` and `f32` numbers.
- Safe to call from many threads.
- A checked example in `docs/python.md`.

## Rust 0.1.1 (2026-12-08)

Maintenance release of the crate `ricemath-extreme`. The 27 functions stay the same as in 0.1.0.

## Rust 0.1.0 (2026-12-08)

First release of the crate `ricemath-extreme`. It needs only the `libm` crate and works without the standard library.

- GEV curve: `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile`.
- GPD curve: `gpd_pdf`, `gpd_ln_pdf`, `gpd_cdf`, `gpd_sf`, `gpd_quantile`.
- Means and variances: `gev_mean`, `gev_variance`, `gpd_mean`, `gpd_variance`.
- L-moments: `gev_l_moments`, `gpd_l_moments`, `sample_l_moments`.
- Fits with probability-weighted moments: `gev_fit_pwm`, `gpd_fit_pwm`.
- Fits with maximum likelihood: `gev_fit_mle`, `gpd_fit_mle`.
- Log-likelihood scores: `gev_log_likelihood`, `gpd_log_likelihood`.
- Return levels: `gev_return_level`, `gpd_return_level`.
- Mean excess for the choice of a threshold: `mean_excess`, `gpd_mean_excess`.
- All functions work with `f32` and `f64` numbers.
- Bad input gives an `Error` that names the input and the reason.
- Values for a shape near 0 stay exact.
- The README gives the range of each function and the measured agreement with independent reference values.

## Not in a release yet

These parts are in the repository but not in a package registry. Build them from a checkout.

- C library `capi/`: static and shared library, a library for programs without the standard library, error codes with details, a header file, and 31 functions in `f64` and `f32`. See `docs/c-api.md`.
- Go, Perl, MATLAB and Octave, and Excel. See the pages in `docs/`.

## Tests, not released yet

- A failed `git` call in the committed-output test now prints git's exit code and stderr. That test runs only on native x86_64 or aarch64 and prints a `NOT-RUN:` line otherwise; `tools/gate.sh` fails on that line.
