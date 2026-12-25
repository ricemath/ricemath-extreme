# Excel XLL

This page has the install and technical text for the XLL. The [Excel page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) is the main page: it describes every function in plain words.

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not
published. The XLL is never code-signed (owner decision D55). Build it locally;
installation is an owner step.

## Which route

The Office.js add-in in `excel/`, where available, serves Excel on the web, Mac
and Windows. The XLL serves Windows desktop Excel and needs no web server.
Its native calls are intended to be faster on large sheets; speed has not been
benchmarked. Both routes use the same names, `EXTREME.<ID>`. Load only one route
at a time to avoid duplicate function names.

## Functions

Every function uses double precision. The table gives arguments in Excel order
and the C function called; C output pointers and lengths are not Excel arguments.
`U` denotes the data unit; `1` denotes dimensionless. Shape is xi: positive shape
has a heavy upper tail. For scipy, `genextreme` uses c = -xi and `genpareto` c = xi.
The library performs no unit conversion. Inputs must be finite.

| Excel name | Arguments with units | C function |
|---|---|---|
| `EXTREME.SAMPLE_L_MOMENTS` | data (U range) | `rm_extreme_sample_l_moments` |
| `EXTREME.GEV_FIT_PWM` | data (U range) | `rm_extreme_gev_fit_pwm` |
| `EXTREME.GPD_FIT_PWM` | data (U range), threshold (U) | `rm_extreme_gpd_fit_pwm` |
| `EXTREME.GEV_FIT_MLE` | data (U range) | `rm_extreme_gev_fit_mle` |
| `EXTREME.GPD_FIT_MLE` | data (U range), threshold (U) | `rm_extreme_gpd_fit_mle` |
| `EXTREME.GEV_LOG_LIKELIHOOD` | data (U range), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_log_likelihood` |
| `EXTREME.GPD_LOG_LIKELIHOOD` | data (U range), threshold (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_log_likelihood` |
| `EXTREME.MEAN_EXCESS` | data (U range), threshold (U) | `rm_extreme_mean_excess` |
| `EXTREME.GEV_RETURN_LEVEL` | period (count), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_return_level` |
| `EXTREME.GPD_RETURN_LEVEL` | period (count), rate (1, (0, 1]), threshold (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_return_level` |
| `EXTREME.GPD_MEAN_EXCESS` | level (U), threshold (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_mean_excess` |
| `EXTREME.GEV_RETURN_LEVEL_GRADIENT` | period (count), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_return_level_gradient` |
| `EXTREME.GEV_RETURN_LEVEL_VARIANCE` | period (count), loc (U), scale (U, > 0), shape (1), cov (covariance range) | `rm_extreme_gev_return_level_variance` |
| `EXTREME.GPD_RETURN_LEVEL_GRADIENT` | period (count), rate (1, (0, 1]), threshold (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_return_level_gradient` |
| `EXTREME.GPD_RETURN_LEVEL_VARIANCE` | period (count), rate (1, (0, 1]), threshold (U), scale (U, > 0), shape (1), cov (covariance range) | `rm_extreme_gpd_return_level_variance` |
| `EXTREME.GEV_PDF` | x (U), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_pdf` |
| `EXTREME.GEV_LN_PDF` | x (U), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_ln_pdf` |
| `EXTREME.GEV_CDF` | x (U), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_cdf` |
| `EXTREME.GEV_SF` | x (U), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_sf` |
| `EXTREME.GEV_QUANTILE` | p (1, [0, 1]), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_quantile` |
| `EXTREME.GPD_PDF` | x (U), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_pdf` |
| `EXTREME.GPD_LN_PDF` | x (U), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_ln_pdf` |
| `EXTREME.GPD_CDF` | x (U), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_cdf` |
| `EXTREME.GPD_SF` | x (U), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_sf` |
| `EXTREME.GPD_QUANTILE` | p (1, [0, 1]), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_quantile` |
| `EXTREME.GEV_MEAN` | loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_mean` |
| `EXTREME.GEV_VARIANCE` | loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_variance` |
| `EXTREME.GPD_MEAN` | loc (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_mean` |
| `EXTREME.GPD_VARIANCE` | loc (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_variance` |
| `EXTREME.GEV_L_MOMENTS` | loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_l_moments` |
| `EXTREME.GPD_L_MOMENTS` | loc (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_l_moments` |
| `EXTREME.GEV_R_LARGEST_LOG_LIKELIHOOD` | data (U range), r (integer count), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_r_largest_log_likelihood` |
| `EXTREME.POINT_PROCESS_LOG_LIKELIHOOD` | data (U range), threshold (U), blocks (count), loc (U), scale (U, > 0), shape (1) | `rm_extreme_point_process_log_likelihood` |
| `EXTREME.GEV_SCORE` | data (U range), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_score` |
| `EXTREME.GEV_OBSERVED_INFORMATION` | data (U range), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_observed_information` |
| `EXTREME.GPD_SCORE` | data (U range), threshold (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_score` |
| `EXTREME.GPD_OBSERVED_INFORMATION` | data (U range), threshold (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_observed_information` |
| `EXTREME.GPD_PROFILE_LOG_LIKELIHOOD` | data (U range), threshold (U), shape (1) | `rm_extreme_gpd_profile_log_likelihood` |
| `EXTREME.GPD_SHAPE_PROFILE_INTERVAL` | data (U range), threshold (U), critical (1) | `rm_extreme_gpd_shape_profile_interval` |
| `EXTREME.GEV_L_KURTOSIS` | shape (1) | `rm_extreme_gev_l_kurtosis` |
| `EXTREME.GPD_L_KURTOSIS` | shape (1) | `rm_extreme_gpd_l_kurtosis` |
| `EXTREME.GEV_RETURN_PERIOD` | level (U), loc (U), scale (U, > 0), shape (1) | `rm_extreme_gev_return_period` |
| `EXTREME.GPD_RETURN_PERIOD` | level (U), rate (1, (0, 1]), threshold (U), scale (U, > 0), shape (1) | `rm_extreme_gpd_return_period` |
| `EXTREME.GEV_RETURN_LEVEL_INTERVAL` | period (count), loc (U), scale (U, > 0), shape (1), cov (covariance range), z (1) | `rm_extreme_gev_return_level_interval` |
| `EXTREME.GPD_RETURN_LEVEL_INTERVAL` | period (count), rate (1, (0, 1]), threshold (U), scale (U, > 0), shape (1), cov (covariance range), z (1) | `rm_extreme_gpd_return_level_interval` |
| `EXTREME.RUNS_CLUSTER_COUNT` | data (U range), threshold (U), run (integer count) | `rm_extreme_runs_cluster_count` |
| `EXTREME.RUNS_EXTREMAL_INDEX` | data (U range), threshold (U), run (integer count) | `rm_extreme_runs_extremal_index` |
| `EXTREME.INTERVALS_EXTREMAL_INDEX` | data (U range), threshold (U) | `rm_extreme_intervals_extremal_index` |
| `EXTREME.HILL_ESTIMATOR` | data (U range), k (integer count) | `rm_extreme_hill_estimator` |
| `EXTREME.MOMENT_ESTIMATOR` | data (U range), k (integer count) | `rm_extreme_moment_estimator` |
| `EXTREME.PICKANDS_ESTIMATOR` | data (U range), k (integer count) | `rm_extreme_pickands_estimator` |

A period counts blocks for GEV and observations for GPD. `blocks` is the point
process exposure count. Probabilities, rates, shape, normal multiplier `z`, and
likelihood cutoff `critical` are dimensionless. `r`, `run`, and `k` must be whole
nonnegative numbers; the core applies each estimator's further size constraints.
There is no selector enum argument: array outputs use the fixed orders below.

- Fit arrays are one row: loc (U), scale (U), shape (1).
- L-moment arrays are one row: l1, l2, l3 (U), t3 (1).
- Gradients are one row in loc, scale, shape order for GEV (1, 1, U),
  or rate, scale, shape order for GPD (U, 1, U).
- Covariance input has nine numeric cells, read row by row, in those same
  parameter orders. Covariance entries have the product of the parameter units.
- Intervals return lower, upper in one row. Return-level intervals use U;
  the shape profile interval uses dimensionless shape.
- Scores use loc, scale, shape order for GEV (1/U, 1/U, 1) and scale, shape
  order for GPD (1/U, 1). Information matrices are flattened row by row in
  those orders, with inverse products of parameter units.
- A profile result is maximizing scale (U), then log-likelihood.
- Densities use 1/U, means and return levels use U, variances use U squared.
  Log densities and log-likelihoods depend on the chosen data unit.
  CDF, SF, L-kurtosis, extremal indices, and tail-index estimates are dimensionless.

Sample and covariance ranges must contain only numbers; text, blank, Boolean
and error cells produce `#VALUE!`. Ranges are flattened row by row. PWM fits,
sample L-moments and tail estimators need ascending data. Maximum likelihood,
ordinary log-likelihood and mean excess accept any order. Runs and intervals
estimators use time order. The r-largest likelihood takes consecutive blocks of
r descending observations. GPD fits keep the supplied threshold as loc.
Array outputs spill horizontally in Excel versions with dynamic arrays; reserve
sufficient empty cells (or enter an array formula in older desktop versions).
See [the C API](c-api.md) for core input and support rules.

### Uncertainty

Existing formulas do not change. For each function that has an uncertain form, the XLL also registers a name with `_U` at the end. The same name cannot work, because a cell holds one number. The arguments are the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0.

The result is a row of value, std_dev and note, with one row for each output. The note cell is empty or holds the `near_limit` warning with the input name. An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell. A negative, infinite or NaN standard deviation gives `#NUM!`. The value has the same bits as the plain function. The [Excel page](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) has a plain and a `_U` formula side by side.

| Excel name | Arguments | C function |
|---|---|---|
| `EXTREME.GEV_PDF_U` | x, loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_pdf_u` |
| `EXTREME.GEV_LN_PDF_U` | x, loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_ln_pdf_u` |
| `EXTREME.GEV_CDF_U` | x, loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_cdf_u` |
| `EXTREME.GEV_SF_U` | x, loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_sf_u` |
| `EXTREME.GEV_QUANTILE_U` | p, loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_quantile_u` |
| `EXTREME.GPD_PDF_U` | x, loc, scale, shape, then a standard deviation for each | `rm_extreme_gpd_pdf_u` |
| `EXTREME.GPD_LN_PDF_U` | x, loc, scale, shape, then a standard deviation for each | `rm_extreme_gpd_ln_pdf_u` |
| `EXTREME.GPD_CDF_U` | x, loc, scale, shape, then a standard deviation for each | `rm_extreme_gpd_cdf_u` |
| `EXTREME.GPD_SF_U` | x, loc, scale, shape, then a standard deviation for each | `rm_extreme_gpd_sf_u` |
| `EXTREME.GPD_QUANTILE_U` | p, loc, scale, shape, then a standard deviation for each | `rm_extreme_gpd_quantile_u` |
| `EXTREME.GEV_MEAN_U` | loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_mean_u` |
| `EXTREME.GEV_VARIANCE_U` | loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_variance_u` |
| `EXTREME.GPD_MEAN_U` | loc, scale, shape, then a standard deviation for each | `rm_extreme_gpd_mean_u` |
| `EXTREME.GPD_VARIANCE_U` | loc, scale, shape, then a standard deviation for each | `rm_extreme_gpd_variance_u` |
| `EXTREME.GEV_L_KURTOSIS_U` | shape, then a standard deviation for each | `rm_extreme_gev_l_kurtosis_u` |
| `EXTREME.GPD_L_KURTOSIS_U` | shape, then a standard deviation for each | `rm_extreme_gpd_l_kurtosis_u` |
| `EXTREME.GEV_RETURN_LEVEL_U` | period, loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_return_level_u` |
| `EXTREME.GPD_RETURN_LEVEL_U` | period, rate, threshold, scale, shape, then a standard deviation for each | `rm_extreme_gpd_return_level_u` |
| `EXTREME.GEV_RETURN_PERIOD_U` | level, loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_return_period_u` |
| `EXTREME.GPD_RETURN_PERIOD_U` | level, rate, threshold, scale, shape, then a standard deviation for each | `rm_extreme_gpd_return_period_u` |
| `EXTREME.GPD_MEAN_EXCESS_U` | level, threshold, scale, shape, then a standard deviation for each | `rm_extreme_gpd_mean_excess_u` |
| `EXTREME.GEV_L_MOMENTS_U` | loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_l_moments_u` |
| `EXTREME.GPD_L_MOMENTS_U` | loc, scale, shape, then a standard deviation for each | `rm_extreme_gpd_l_moments_u` |
| `EXTREME.GEV_RETURN_LEVEL_GRADIENT_U` | period, loc, scale, shape, then a standard deviation for each | `rm_extreme_gev_return_level_gradient_u` |
| `EXTREME.GPD_RETURN_LEVEL_GRADIENT_U` | period, rate, threshold, scale, shape, then a standard deviation for each | `rm_extreme_gpd_return_level_gradient_u` |

## Errors

`#NUM!` means invalid numeric input or no finite value: for example a nonpositive
scale, probability outside [0, 1], unsupported observation in a log density,
divergent moment, or an invalid integer count. `#VALUE!` means range conversion
failed, allocation failed, or another core error occurred, including failure to
converge. No detailed C error record is exposed to a worksheet.

The core error-kind enum numbers are 0 success, 1 invalid_input, 2 no_value,
3 no_convergence, 4 null_pointer, 5 panic, 6 unknown_error. Kinds 1 and 2 map to
`#NUM!`; other nonzero kinds map to `#VALUE!`. The Excel error constants in the
local ABI are `xlerrNum = 36` and `xlerrValue = 15`.

## Build

Run from the repository root. Prerequisites include the repository Rust
toolchain, the `x86_64-pc-windows-gnu` Rust target, mingw-w64
(`x86_64-w64-mingw32-gcc`), clang-tidy, cppcheck and Wine. Install prerequisites
before running the gate; it does not fetch them. The full gate also checks the
other language bindings and requires their declared tools.

```sh
nice -n 10 bash tools/gate.sh
```

The gate builds the C static library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-extreme-capi
nice -n 10 cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-extreme-capi --lib --crate-type staticlib -- --print native-static-libs
```

It links the reported native libraries into both the XLL and test harness.
The add-in output is `target/xll/ricemath_extreme.xll`; the harness is
`target/xll/harness.exe`. `-static-libgcc` embeds the MinGW TLS runtime so Excel
and Wine need no compiler DLL. The build has no signing step and no certificate
placeholder. A successful full gate ends with `GATE GREEN`.

## Install and unblock (owner steps)

1. Copy `target/xll/ricemath_extreme.xll` to a folder you trust and can keep at a
   stable path. Use a locally built or otherwise trusted copy.
2. For a downloaded file, right-click the XLL in Windows Explorer and choose
   **Properties**. On **General**, tick **Unblock**, then **Apply** and **OK**.
   Do this before adding the file to Excel. If Unblock is absent, Windows has
   not offered that file-level action.
3. Open 64-bit desktop Excel. Select **File > Options > Add-ins**. In **Manage**,
   choose **Excel Add-ins**, then **Go > Browse**. Select the XLL and enable it.
4. Use a formula such as `=EXTREME.GEV_CDF(0,0,1,0)` (local Excel settings may
   require semicolons). Keep only one EXTREME add-in route enabled.

The XLL is never signed (D55). Windows SmartScreen or Excel may warn about an
unsigned add-in. Unblock does not sign the file and does not override an
organization's policy. Follow that policy; ask the owner or administrator if
Excel still blocks the trusted file. There is no signing or certificate setup.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own interface declarations,
written as own text from the public reference. No Microsoft SDK file is in the
tree or fetched by this build. The declarations use the repository's
MIT OR Apache-2.0 licence; they do not incorporate an SDK header or its licence.
The header reserves space for unused union alternatives. Compile-time size checks
pin 64-bit pointers, 2-byte XCHAR, the XLOPER12 type offset at 24 bytes, and total
size at 32 bytes. These checks pin the supported layout; they do not establish
support for 32-bit Excel. No external reference text is reproduced here.

## Lint and tests

The gate uses C11 and gcc flags `-O2 -Wall -Wextra -Wpedantic -Wconversion
-Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual
-Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla
-fanalyzer -Werror`, with `-Icapi/include -Iexcel-xll/src`. It runs clang-tidy
with `excel-xll/.clang-tidy` and the Windows GNU target, placing the MinGW
headers after clang's standard headers with `-idirafter`. It runs cppcheck with
`--force --platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11 -D_WIN64`.
Any narrow lint exception uses `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.
`--force` checks every preprocessor configuration of the shared UDF definitions.

The harness supplies the Excel callback, checks registration and lifecycle,
and replays native Rust fixture results through every exported UDF, checking
bits and errors. It includes `excel-xll/tests/replay.c` for shared replay helpers
and links `excel-xll/tests/docs.c` as a separate translation unit. Both units
receive the gcc, clang-tidy and cppcheck checks above. The document check requires
exactly one function-table
row for every registered Excel id, calls three UDFs from different modules and
one numeric error case, then compares the following example block line by line.
A difference fails the harness and prints the first differing line.

The gate generates `target/xll/fixture_results.tsv` with the wasm crate's native
`fixture_results` example, then runs:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_extreme.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is isolated in `target/xll/wine`. The DLL overrides disable
mscoree and mshtml. Run from the repository root so the harness finds this guide
at `docs/excel-xll.md`. The harness tests the ABI without launching real Excel;
interactive installation remains an owner step.

## Example

These worksheet calls demonstrate a GEV probability, a GPD mean and a GEV return
level, followed by a scale error. The harness prints numbers with 12 significant
digits (`%.12g`), without padding trailing zeros.

<!-- expected output of the XLL harness example -->
```text
EXTREME.GEV_CDF(0,0,1,0): 0.367879441171
EXTREME.GPD_MEAN(10,2,0.1): 12.2222222222
EXTREME.GEV_RETURN_LEVEL(100,10,2,0.1): 21.6819524759
EXTREME.GEV_CDF(0,0,-1,0): #NUM!
```
