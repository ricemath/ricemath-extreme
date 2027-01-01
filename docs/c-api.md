# ricemath-extreme, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

Some events are rare but large: a flood, a storm gust, a day of heavy rain. People must plan for them, but they have seen only a few in their records. This library helps you answer questions such as "How high must the wall be to hold the worst flood in 100 years?" It fits a simple curve to your measured data. Then it uses the curve to give you numbers about the rare events. Engineers, water scientists, climate scientists and insurers do this kind of work. For example, you give the library 40 yearly peak river heights. It tells you the height that a flood passes only once in 100 years, on average.

This page is for C programs. The functions have the prefix `rm_extreme_`. The header `ricemath_extreme.h` also works in C++ (it has `extern "C"` guards).

## Install

The C library is in this repository. It is in no package registry. To build from source, use a checkout. You need a Rust toolchain (1.85 or newer) and a C compiler for the C99 standard. Platform: Linux with the `cc` command. The examples are built and run on Linux only.

```sh
cargo build --release -p ricemath-extreme-capi
cc -std=c99 -I capi/include prog.c target/release/libricemath_extreme_capi.a -ldl -lpthread -lm -o prog
./prog
```

For the shared library on Linux:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_extreme_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself `libricemath_extreme_capi.so` (Linux) or `@rpath/libricemath_extreme_capi.dylib` (macOS). A program finds it through an rpath or a standard folder, not through the build folder, so copy the library next to the program or into a standard folder.

The import line is:

```c
#include "ricemath_extreme.h"
```

## Prebuilt archives

Download the archives from [GitHub Releases](https://github.com/ricemath/ricemath-extreme/releases).
The file name is `ricemath-extreme-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-extreme-capi-<version>-<target>.zip`.

| Archive suffix | Target | Platform | Use |
|---|---|---|---|
| `<target>` | `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | Normal archive. Recommended. |
| `<target>` | `aarch64-unknown-linux-gnu` | Linux, ARM64, glibc | Normal archive. Recommended. |
| `<target>` | `x86_64-apple-darwin` | macOS, Intel | Normal archive. Recommended. |
| `<target>` | `aarch64-apple-darwin` | macOS, Apple silicon | Normal archive. Recommended. |
| `<target>` | `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | Normal archive. Recommended. |
| `<target>` | `aarch64-pc-windows-msvc` | Windows, ARM64, MSVC | Normal archive. Recommended. |
| `<target>-x86-64-v3` | `x86_64-unknown-linux-gnu` | Linux, x86-64 level v3 | Processors with AVX2 |
| `<target>-x86-64-v4` | `x86_64-unknown-linux-gnu` | Linux, x86-64 level v4 | Processors with AVX-512 |
| `<target>-x86-64-v3` | `x86_64-pc-windows-msvc` | Windows, x86-64 level v3 | Processors with AVX2 |
| `<target>-x86-64-v4` | `x86_64-pc-windows-msvc` | Windows, x86-64 level v4 | Processors with AVX-512 |

The normal archive is built for the baseline processor and runs on every processor of its target.
A level archive is named `ricemath-extreme-capi-<version>-<target>-<level>`.
It is built for a fixed processor level with fused multiply-add turned off, so its results have the same bits as the normal archive.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. It lists `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for the levels that the processor has.
A program stops on a processor below the level of its archive.
If a release builds a level on a runner that lacks it, the release text has a line `<target> <level>: built and not run`.

Each archive has a directory with the same base name.
It contains `include/ricemath_extreme.h`, the libraries in `lib/`, and the license files.
Linux and macOS include shared and static libraries.
Windows includes the DLL, its `.dll.lib` import library, and the static `.lib` library.
Linux archives use the glibc version of Ubuntu 24.04 or newer.
Use the MSVC tools for the Windows libraries.

Download `SHA256SUMS.txt` and all ten archives from the same release.
Keep them in one directory.
Run this command in that directory:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
Extract the archive for your target.
Use its `include/` and `lib/` paths in your compiler commands.
A prebuilt archive does not need Rust to compile a C program.

The C archive workflow builds on `v*` and `c-v*` tag pushes.
The tag version must match `Cargo.toml` and `capi/Cargo.toml`.
A manual workflow run stores build artifacts only.
It does not create or update a release.

## Quick start

A program that gets a result. It fits a GEV curve to 12 sorted yearly peaks and gives the 100-year level.

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double sample[12] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8, 14.2, 15.9, 17.5, 21.0};
    rm_extreme_params fit;
    double level;
    if (rm_extreme_gev_fit_pwm(sample, 12, &fit, NULL) != 0) {
        return 1;
    }
    if (rm_extreme_gev_return_level(100.0, fit.loc, fit.scale, fit.shape, &level, NULL) != 0) {
        return 1;
    }
    printf("loc=%.15g scale=%.15g shape=%.15g\n", fit.loc, fit.scale, fit.shape);
    printf("100-block level=%.15g\n", level);
    return 0;
}
```

Output:

```text
loc=10.8567729575388 scale=2.96815874849151 shape=0.0779285134593995
100-block level=27.2787550135909
```

A program that shows an error. The `scale` is negative, so the call fails. The code `769` is kind 1 and position 2 (the third argument).

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    rm_extreme_error_detail detail;
    int32_t code = rm_extreme_gev_cdf(12.0, 10.0, -1.0, 0.1, &out, &detail);
    if (code != 0) {
        printf("code=%d kind=%d (%s)\n", (int)code, (int)rm_extreme_error_kind(code),
               rm_extreme_error_kind_name(code));
        printf("field=%s reason=%s\n", detail.field, detail.reason);
        return 0;
    }
    printf("cdf=%.15g\n", out);
    return 0;
}
```

Output:

```text
code=769 kind=1 (invalid_input)
field=scale reason=must be finite and greater than 0
```

The longer program [capi/examples/example.c](https://github.com/ricemath/ricemath-extreme/blob/main/capi/examples/example.c) gives more calls. It is run, and its output is compared with this block:

<!-- expected output of capi/examples/example.c -->
```text
gev_quantile: 21.6819524759265
gev_cdf: 0.99
gev_return_level: 21.6819524759265
gev_return_level_gradient: 1 5.84097623796323 28.9221844256409
gev_return_level_variance: 9.08726758775685
gev_l_moments: 11.3725740423864 1.53398364233537 0.361751343146972 0.235824772287815
sample_l_moments: 10.65 1.13214285714286 0.114285714285714 0.100946372239748
gev_fit_pwm: 9.79397852383651 1.79104343810094 -0.110337715847086
mean_excess: 2.5
gev_quantile_f32: 21.6819553
gev_mean error: code=2 kind=2 no_value
gev_cdf error: code=769 kind=1 invalid_input position=2 field=scale reason=must be finite and greater than 0
```


## Number types

Each function with real numbers has a `double` call. Three more forms exist for the scalar functions that the list `docs/number-forms.tsv` marks.

- `_f32` takes and gives `float`. Every function has it.
- `_ratio` takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real parameter. A ratio is rounded one time to `double`. A result that is exact is an `rm_ratio`. A result that does not fit in it is an error. A denominator of 0 is an error. A ratio with an integer value that `double` cannot hold is an error when the result is rounded; exact-result forms retain that integer.
- `_i64` takes an `int64_t` for each real parameter and gives what `_ratio` gives. It is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. `_i64` refuses an integer that `double` cannot hold, for example 2^53 + 1, with kind 1 and the position of the parameter. An `int32_t` goes into `_i64` with no loss.

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    float single;
    double rounded;
    rm_ratio exact;
    const rm_ratio ten = {10, 1}, two = {2, 1}, half = {1, 2};
    rm_extreme_gev_cdf_f32(0.0f, 0.0f, 1.0f, 0.0f, &single, NULL);
    printf("f32: %.7g\n", (double)single);
    rm_extreme_gev_cdf_i64(0, 0, 1, 0, &rounded, NULL);
    printf("i64: %.15g\n", rounded);
    rm_extreme_gpd_mean_ratio(ten, two, half, &exact, NULL);
    printf("ratio: %lld/%lld\n", (long long)exact.num, (long long)exact.den);
    printf("2^53 + 1: code=%d\n", (int)rm_extreme_gev_cdf_i64(9007199254740993LL, 0, 1, 0, &rounded, NULL));
    return 0;
}
```

Output:

```text
f32: 0.3678795
i64: 0.367879441171442
ratio: 14/1
2^53 + 1: code=257
```

These functions have no `_ratio` or `_i64` form, because their input is a list, a structure or an array that the binding cannot carry without an allocation by the library, or because their result is not one number: `rm_extreme_gev_fit_mle`, `rm_extreme_gpd_fit_mle`, `rm_extreme_gpd_profile_log_likelihood`, `rm_extreme_gpd_shape_profile_interval`, `rm_extreme_gev_log_likelihood`, `rm_extreme_gpd_log_likelihood`, `rm_extreme_gev_r_largest_log_likelihood`, `rm_extreme_point_process_log_likelihood`, `rm_extreme_gev_score`, `rm_extreme_gev_observed_information`, `rm_extreme_gpd_score`, `rm_extreme_gpd_observed_information`, `rm_extreme_gev_l_moments`, `rm_extreme_gpd_l_moments`, `rm_extreme_gev_fit_pwm`, `rm_extreme_gpd_fit_pwm`, `rm_extreme_gev_return_level_gradient`, `rm_extreme_gev_return_level_variance`, `rm_extreme_gpd_return_level_gradient`, `rm_extreme_gpd_return_level_variance`, `rm_extreme_gev_return_level_interval`, `rm_extreme_gpd_return_level_interval`, `rm_extreme_sample_l_moments`, `rm_extreme_runs_cluster_count`, `rm_extreme_runs_extremal_index`, `rm_extreme_intervals_extremal_index`, `rm_extreme_mean_excess`, `rm_extreme_hill_estimator`, `rm_extreme_moment_estimator`, `rm_extreme_pickands_estimator`.

## Functions

Each function has a `double` call and a `_f32` call. The index links to the section of each function.

| Function |
|---|
| [`rm_extreme_sample_l_moments`](#sample_l_moments) |
| [`rm_extreme_gev_fit_pwm`](#gev_fit_pwm) |
| [`rm_extreme_gpd_fit_pwm`](#gpd_fit_pwm) |
| [`rm_extreme_gev_fit_mle`](#gev_fit_mle) |
| [`rm_extreme_gpd_fit_mle`](#gpd_fit_mle) |
| [`rm_extreme_gev_log_likelihood`](#gev_log_likelihood) |
| [`rm_extreme_gpd_log_likelihood`](#gpd_log_likelihood) |
| [`rm_extreme_mean_excess`](#mean_excess) |
| [`rm_extreme_gev_return_level`](#gev_return_level) |
| [`rm_extreme_gpd_return_level`](#gpd_return_level) |
| [`rm_extreme_gpd_mean_excess`](#gpd_mean_excess) |
| [`rm_extreme_gev_pdf`](#gev_pdf) |
| [`rm_extreme_gev_ln_pdf`](#gev_ln_pdf) |
| [`rm_extreme_gev_cdf`](#gev_cdf) |
| [`rm_extreme_gev_sf`](#gev_sf) |
| [`rm_extreme_gev_quantile`](#gev_quantile) |
| [`rm_extreme_gpd_pdf`](#gpd_pdf) |
| [`rm_extreme_gpd_ln_pdf`](#gpd_ln_pdf) |
| [`rm_extreme_gpd_cdf`](#gpd_cdf) |
| [`rm_extreme_gpd_sf`](#gpd_sf) |
| [`rm_extreme_gpd_quantile`](#gpd_quantile) |
| [`rm_extreme_gev_mean`](#gev_mean) |
| [`rm_extreme_gev_variance`](#gev_variance) |
| [`rm_extreme_gpd_mean`](#gpd_mean) |
| [`rm_extreme_gpd_variance`](#gpd_variance) |
| [`rm_extreme_gev_l_moments`](#gev_l_moments) |
| [`rm_extreme_gpd_l_moments`](#gpd_l_moments) |

### sample_l_moments

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

- **Call:**

  ```c
  int32_t rm_extreme_sample_l_moments(const double *data, size_t data_len, rm_extreme_l_moments *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_sample_l_moments_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | data unit | your sample, in ascending order. At least 3 values, all finite. | Not `NULL`, even when `data_len` is 0. |
  | `data_len` | `size_t` | count | Number of values in `data`. | `data` must hold this many values. |
  | `out` | `rm_extreme_l_moments *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The four L-moment fields. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double data[12] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8, 14.2, 15.9, 17.5, 21.0};
    rm_extreme_l_moments out;
    int32_t code = rm_extreme_sample_l_moments(data, 12, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("l1=%.15g l2=%.15g l3=%.15g t3=%.15g\n", out.l1, out.l2, out.l3, out.t3);
    }
    return 0;
}
```

Output:

```text
code=0
l1=12.8166666666667 l2=2.22272727272727 l3=0.491212121212121 t3=0.220995228357192
```

- **Method:** Computes the sample L-moments from weighted sums of the sorted data.

### gev_fit_pwm

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

- **Call:**

  ```c
  int32_t rm_extreme_gev_fit_pwm(const double *data, size_t data_len, rm_extreme_params *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_fit_pwm_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | data unit | your block maxima, in ascending order. At least 3 values, all finite. | Not `NULL`, even when `data_len` is 0. |
  | `data_len` | `size_t` | count | Number of values in `data`. | `data` must hold this many values. |
  | `out` | `rm_extreme_params *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The fitted `loc`, `scale` and `shape`. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double data[12] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8, 14.2, 15.9, 17.5, 21.0};
    rm_extreme_params out;
    int32_t code = rm_extreme_gev_fit_pwm(data, 12, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("loc=%.15g scale=%.15g shape=%.15g\n", out.loc, out.scale, out.shape);
    }
    return 0;
}
```

Output:

```text
code=0
loc=10.8567729575388 scale=2.96815874849151 shape=0.0779285134593995
```

- **Method:** Matches the sample L-moments to the curve L-moments (probability-weighted moments).

### gpd_fit_pwm

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_fit_pwm(const double *data, size_t data_len, double threshold, rm_extreme_params *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_fit_pwm_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | data unit | your values, in ascending order. At least 3 values, all finite and all at least the threshold. | Not `NULL`, even when `data_len` is 0. |
  | `data_len` | `size_t` | count | Number of values in `data`. | `data` must hold this many values. |
  | `threshold` | `double` | data unit | the high value that you chose. | Finite. |
  | `out` | `rm_extreme_params *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double data[12] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8, 14.2, 15.9, 17.5, 21.0};
    rm_extreme_params out;
    int32_t code = rm_extreme_gpd_fit_pwm(data, 12, 8.0, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("loc=%.15g scale=%.15g shape=%.15g\n", out.loc, out.scale, out.shape);
    }
    return 0;
}
```

Output:

```text
code=0
loc=8 scale=5.62108611679164 shape=-0.167007498295842
```

- **Method:** Matches the sample L-moments of the excesses to the curve L-moments (probability-weighted moments).

### gev_fit_mle

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

- **Call:**

  ```c
  int32_t rm_extreme_gev_fit_mle(const double *data, size_t data_len, rm_extreme_params *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_fit_mle_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | data unit | your block maxima, in any order. At least 3 values, all finite, not all equal. | Not `NULL`, even when `data_len` is 0. |
  | `data_len` | `size_t` | count | Number of values in `data`. | `data` must hold this many values. |
  | `out` | `rm_extreme_params *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The fitted `loc`, `scale` and `shape`. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double data[12] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8, 14.2, 15.9, 17.5, 21.0};
    rm_extreme_params out;
    int32_t code = rm_extreme_gev_fit_mle(data, 12, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("loc=%.15g scale=%.15g shape=%.15g\n", out.loc, out.scale, out.shape);
    }
    return 0;
}
```

Output:

```text
code=0
loc=10.9324387056053 scale=2.62405183029216 shape=0.135420618251158
```

- **Method:** Maximum likelihood, with a numerical search.

### gpd_fit_mle

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_fit_mle(const double *data, size_t data_len, double threshold, rm_extreme_params *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_fit_mle_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | data unit | your values, in any order. At least 3 values, all finite and all at least the threshold, not all equal. | Not `NULL`, even when `data_len` is 0. |
  | `data_len` | `size_t` | count | Number of values in `data`. | `data` must hold this many values. |
  | `threshold` | `double` | data unit | the high value that you chose. | Finite. |
  | `out` | `rm_extreme_params *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double data[12] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8, 14.2, 15.9, 17.5, 21.0};
    rm_extreme_params out;
    int32_t code = rm_extreme_gpd_fit_mle(data, 12, 8.0, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("loc=%.15g scale=%.15g shape=%.15g\n", out.loc, out.scale, out.shape);
    }
    return 0;
}
```

Output:

```text
code=0
loc=8 scale=7.2729810051836 shape=-0.474590029326945
```

- **Method:** Maximum likelihood, with a numerical search.

### gev_log_likelihood

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

- **Call:**

  ```c
  int32_t rm_extreme_gev_log_likelihood(const double *data, size_t data_len, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_log_likelihood_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | data unit | your block maxima, in any order. At least 1 value, all finite. | Not `NULL`, even when `data_len` is 0. |
  | `data_len` | `size_t` | count | Number of values in `data`. | `data` must hold this many values. |
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The score (no unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double data[12] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8, 14.2, 15.9, 17.5, 21.0};
    double out;
    int32_t code = rm_extreme_gev_log_likelihood(data, 12, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
-32.6490498491897
```

- **Method:** Adds up the log density of each value.

### gpd_log_likelihood

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_log_likelihood(const double *data, size_t data_len, double threshold, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_log_likelihood_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | data unit | your values, in any order. At least 1 value, all finite and all inside the range of the curve. | Not `NULL`, even when `data_len` is 0. |
  | `data_len` | `size_t` | count | Number of values in `data`. | `data` must hold this many values. |
  | `threshold` | `double` | data unit | the high value that you chose. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The score (no unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double data[12] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8, 14.2, 15.9, 17.5, 21.0};
    double out;
    int32_t code = rm_extreme_gpd_log_likelihood(data, 12, 8.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
-35.424079240533
```

- **Method:** Adds up the log density of each value.

### mean_excess

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

- **Call:**

  ```c
  int32_t rm_extreme_mean_excess(const double *data, size_t data_len, double threshold, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_mean_excess_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | data unit | your values, in any order. At least 1 value, all finite. | Not `NULL`, even when `data_len` is 0. |
  | `data_len` | `size_t` | count | Number of values in `data`. | `data` must hold this many values. |
  | `threshold` | `double` | data unit | finite. | - |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The average excess (data unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    const double data[12] = {8.1, 9.0, 9.4, 10.2, 10.9, 11.5, 12.3, 13.8, 14.2, 15.9, 17.5, 21.0};
    double out;
    int32_t code = rm_extreme_mean_excess(data, 12, 10.0, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
4.14444444444444
```

- **Method:** Averages `x - threshold` over the values above the threshold.

### gev_return_level

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

- **Call:**

  ```c
  int32_t rm_extreme_gev_return_level(double period, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_return_level_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | `double` | number of blocks, such as years | finite, above 1. | - |
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The return level (data unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gev_return_level(100.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
21.6819524759265
```

- **Method:** Takes the quantile at `1 - 1 / period`.

### gpd_return_level

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_return_level(double period, double rate, double threshold, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_return_level_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `period` | `double` | number of observations | finite, above 0. | - |
  | `rate` | `double` | no unit | the share of observations above the threshold. | Finite, above 0, at most 1. |
  | `threshold` | `double` | data unit | finite. | - |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The return level (data unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gpd_return_level(100.0, 0.1, 8.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
13.1785082358833
```

- **Method:** Evaluates the GPD quantile for the chance `1 / (period * rate)`.

### gpd_mean_excess

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_mean_excess(double level, double threshold, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_mean_excess_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `level` | `double` | data unit | finite, at least the threshold. | - |
  | `threshold` | `double` | data unit | finite. | - |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite, below 1. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The average excess (data unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gpd_mean_excess(15.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
2.77777777777778
```

- **Method:** Evaluates the closed formula `(scale + shape * (level - threshold)) / (1 - shape)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### gev_pdf

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

- **Call:**

  ```c
  int32_t rm_extreme_gev_pdf(double x, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_pdf_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | data unit | the value to look at. | Finite. |
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gev_pdf(12.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
0.119182130460015
```

- **Method:** Evaluates the GEV density formula.

### gev_ln_pdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

- **Call:**

  ```c
  int32_t rm_extreme_gev_ln_pdf(double x, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_ln_pdf_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | data unit | the value to look at. | Finite. |
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The log of the density (no unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gev_ln_pdf(12.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
-2.12710244783705
```

- **Method:** Takes the log of the GEV density in one step, so no precision is lost.

### gev_cdf

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

- **Call:**

  ```c
  int32_t rm_extreme_gev_cdf(double x, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_cdf_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | data unit | the value to look at. | Finite. |
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** A probability from 0 to 1. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gev_cdf(12.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
0.680081054970499
```

- **Method:** Evaluates the GEV cumulative formula.

### gev_sf

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

- **Call:**

  ```c
  int32_t rm_extreme_gev_sf(double x, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_sf_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | data unit | the value to look at. | Finite. |
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** A probability from 0 to 1. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gev_sf(12.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
0.319918945029501
```

- **Method:** Evaluates the GEV survival formula in a way that keeps small chances exact.

### gev_quantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

- **Call:**

  ```c
  int32_t rm_extreme_gev_quantile(double p, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_quantile_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` | no unit | the cumulative probability. | From 0 to 1, with 0 and 1 allowed. |
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The value (data unit) that a block maximum stays below with probability `p`. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gev_quantile(0.99, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
21.6819524759265
```

- **Method:** Inverts the GEV cumulative formula.

### gpd_pdf

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_pdf(double x, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_pdf_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | data unit | the value to look at. | Finite. |
  | `loc` | `double` | data unit | the threshold. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gpd_pdf(12.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
0.175246949740696
```

- **Method:** Evaluates the GPD density formula.

### gpd_ln_pdf

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_ln_pdf(double x, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_ln_pdf_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | data unit | the value to look at. | Finite. |
  | `loc` | `double` | data unit | the threshold. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The log of the density (no unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gpd_ln_pdf(12.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
-1.74155915840752
```

- **Method:** Takes the log of the GPD density in one step.

### gpd_cdf

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_cdf(double x, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_cdf_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | data unit | the value to look at. | Finite. |
  | `loc` | `double` | data unit | the threshold. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gpd_cdf(12.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
0.614456710570468
```

- **Method:** Evaluates the GPD cumulative formula.

### gpd_sf

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_sf(double x, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_sf_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | data unit | the value to look at. | Finite. |
  | `loc` | `double` | data unit | the threshold. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gpd_sf(12.0, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
0.385543289429532
```

- **Method:** Evaluates the GPD survival formula.

### gpd_quantile

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_quantile(double p, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_quantile_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` | no unit | the cumulative probability. | From 0 to 1, with 0 and 1 allowed. |
  | `loc` | `double` | data unit | the threshold. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The value (data unit) that an excess stays below with probability `p`. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above). The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gpd_quantile(0.99, 10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
21.6978638492223
```

- **Method:** Inverts the GPD cumulative formula.

### gev_mean

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

- **Call:**

  ```c
  int32_t rm_extreme_gev_mean(double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_mean_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite, below 1. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The mean (data unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gev_mean(10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
11.3725740423864
```

- **Method:** Evaluates the closed formula for the GEV mean, which uses the gamma function.

### gev_variance

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

- **Call:**

  ```c
  int32_t rm_extreme_gev_variance(double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_variance_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite, below 1/2. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The variance (data unit squared). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gev_variance(10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
8.90496429283296
```

- **Method:** Evaluates the closed formula for the GEV variance, which uses the gamma function.

### gpd_mean

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_mean(double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_mean_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | `double` | data unit | the threshold. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite, below 1. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The mean (data unit). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gpd_mean(10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
12.2222222222222
```

- **Method:** Evaluates the closed formula `loc + scale / (1 - shape)`.

### gpd_variance

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_variance(double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_variance_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | `double` | data unit | the threshold. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite, below 1/2. |
  | `out` | `double *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The variance (data unit squared). The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    double out;
    int32_t code = rm_extreme_gpd_variance(10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

Output:

```text
code=0
6.17283950617284
```

- **Method:** Evaluates the closed formula for the GPD variance.

### gev_l_moments

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

- **Call:**

  ```c
  int32_t rm_extreme_gev_l_moments(double loc, double scale, double shape, rm_extreme_l_moments *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gev_l_moments_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | `double` | data unit | where the curve sits. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite, below 1. |
  | `out` | `rm_extreme_l_moments *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The four L-moment fields, in data units except `t3`. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    rm_extreme_l_moments out;
    int32_t code = rm_extreme_gev_l_moments(10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("l1=%.15g l2=%.15g l3=%.15g t3=%.15g\n", out.l1, out.l2, out.l3, out.t3);
    }
    return 0;
}
```

Output:

```text
code=0
l1=11.3725740423864 l2=1.53398364233537 l3=0.361751343146972 t3=0.235824772287815
```

- **Method:** Evaluates the closed formulas for the GEV L-moments.

### gpd_l_moments

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

- **Call:**

  ```c
  int32_t rm_extreme_gpd_l_moments(double loc, double scale, double shape, rm_extreme_l_moments *out, rm_extreme_error_detail *detail);
  ```

  The single precision call is `rm_extreme_gpd_l_moments_f32`. It takes `float` for every `double` and writes `float` results.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `loc` | `double` | data unit | the threshold. | Finite. |
  | `scale` | `double` | data unit | how wide the curve is. | Finite, above 0. |
  | `shape` | `double` | no unit | how heavy the tail is. | Finite, below 1. |
  | `out` | `rm_extreme_l_moments *` | see Result | Where the library writes the result. | Not `NULL`. Writable. Must not overlap another argument. |
  | `detail` | `rm_extreme_error_detail *` | none | Caller-owned error details. | May be `NULL`. |

- **Result:** The four L-moment fields, in data units except `t3`. The function returns 0 on success and writes the result through the output pointers. On an error it changes none of them.

- **Errors:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite. The return value is then not 0: it holds the error kind and the position of the bad argument (see [Errors](#errors)). Correct that input. A `NULL` required pointer gives kind 4.

- **Example:**

<!-- c-example -->
```c
#include <stdio.h>
#include "ricemath_extreme.h"
int main(void)
{
    rm_extreme_l_moments out;
    int32_t code = rm_extreme_gpd_l_moments(10.0, 2.0, 0.1, &out, NULL);
    printf("code=%d\n", (int)code);
    if (code == 0) {
        printf("l1=%.15g l2=%.15g l3=%.15g t3=%.15g\n", out.l1, out.l2, out.l3, out.t3);
    }
    return 0;
}
```

Output:

```text
code=0
l1=12.2222222222222 l2=1.16959064327485 l3=0.443637830207703 t3=0.379310344827586
```

- **Method:** Evaluates the closed formulas for the GPD L-moments.

### More exports

The header has more functions than the sections above. Each has a `_f32` call and ends with `detail`. The comment above each declaration in the header says what it does.

- `t rm_extreme_error_kind(int32_t code)`
- `t rm_extreme_gev_return_level_gradient(double period, double loc, double scale, double shape, double *out_loc, double *out_scale, double *out_shape, rm_extreme_error_detail *detail)`
- `t rm_extreme_gev_return_level_variance(double period, double loc, double scale, double shape, const double *cov, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gpd_return_level_gradient(double period, double rate, double threshold, double scale, double shape, double *out_rate, double *out_scale, double *out_shape, rm_extreme_error_detail *detail)`
- `t rm_extreme_gpd_return_level_variance(double period, double rate, double threshold, double scale, double shape, const double *cov, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gev_r_largest_log_likelihood(const double *data, size_t data_len, size_t r, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_point_process_log_likelihood(const double *data, size_t data_len, double threshold, double blocks, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gev_score(const double *data, size_t data_len, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gev_observed_information(const double *data, size_t data_len, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gpd_score(const double *data, size_t data_len, double threshold, double scale, double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gpd_observed_information(const double *data, size_t data_len, double threshold, double scale, double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gpd_profile_log_likelihood(const double *data, size_t data_len, double threshold, double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gpd_shape_profile_interval(const double *data, size_t data_len, double threshold, double critical, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gev_l_kurtosis(double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gpd_l_kurtosis(double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gev_return_period(double level, double loc, double scale, double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gpd_return_period(double level, double rate, double threshold, double scale, double shape, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gev_return_level_interval(double period, double loc, double scale, double shape, const double *cov, double z, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_gpd_return_level_interval(double period, double rate, double threshold, double scale, double shape, const double *cov, double z, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_runs_cluster_count(const double *data, size_t data_len, double threshold, size_t run, size_t *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_runs_extremal_index(const double *data, size_t data_len, double threshold, size_t run, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_intervals_extremal_index(const double *data, size_t data_len, double threshold, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_hill_estimator(const double *data, size_t data_len, size_t k, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_moment_estimator(const double *data, size_t data_len, size_t k, double *out, rm_extreme_error_detail *detail)`
- `t rm_extreme_pickands_estimator(const double *data, size_t data_len, size_t k, double *out, rm_extreme_error_detail *detail)`

### Measured sample forms available in Rust

| Rust function | Reason |
|---|---|
| `gev_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `gpd_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `gev_r_largest_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `point_process_log_likelihood_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |
| `mean_excess_u` | Not exported: the measured-sample and caller-workspace interface is available through Rust only. |

## Errors

Each function that can fail returns `int32_t`. The value 0 means success. Any other value is `kind + 256 * (position + 1)`, or the kind alone when no argument applies. The `position` is the zero-based place of the argument in the C parameter list.

| Kind | Name | Meaning |
|---|---|---|
| 0 | `ok` | Success. |
| 1 | `invalid_input` | An input is outside its limits. |
| 2 | `no_value` | The result does not exist or is not finite. |
| 3 | `no_convergence` | The fit did not converge. |
| 4 | `null_pointer` | A required pointer is `NULL`. |
| 5 | `panic` | An internal fault was caught. |
| 6 | `unknown_error` | An error of an unknown kind. |

- `rm_extreme_error_kind(code)` gives the kind.
- `rm_extreme_error_kind_name(code)` takes the full code and gives a static name. Do not free it.
- `rm_extreme_version(void)` gives a static version string. Do not free it.
- Pass a `rm_extreme_error_detail` to get the field name (`field`) and the reason (`reason`) as text. Pass `NULL` when you do not need them. The struct is all zero after a success.
- The library keeps no state. There is no `last_error` function. Each call needs its own detail struct when calls run at the same time.

The second program in Quick start shows an error with its details.

## Measured values and notes

The optional header `ricemath_extreme_uncertain.h` includes the plain header, which stays unchanged. It defines four types, each in its own guard: `rm_measured` and `rm_measured_out` (`double`), `rm_measured_f32` and `rm_measured_out_f32` (`float`). Each has `value` and `std_dev`. The output types add an `int32_t note`.

**Callers must inspect `note`.** A call with a note returns status 0. The note is 0 when there is nothing to report. Otherwise it is `kind + 256 * (input position + 1)`, or the kind alone for a seam with no named input.

| Kind | Name | Meaning |
|---|---|---|
| 1 | `near_limit` | The result is near a limit of the function. |
| 2 | `unavailable` | `value` and `std_dev` are NaN. |

- `rm_extreme_note_text(note)` gives a static text for a note. Do not free it.
- A `std_dev` that is negative, infinite or NaN gives error kind 7 (`RM_EXTREME_INVALID_STD_DEV`; `rm_extreme_error_kind_name` still gives `unknown` for it), with the field `std_dev`. The call writes no output.

### Measured calls

Each function that accepts uncertain real inputs has four more exports: `rm_extreme_<name>_u`, `rm_extreme_<name>_f32_u`, `rm_extreme_<name>_propagate` and `rm_extreme_<name>_f32_propagate`. The optional header declares them.

- A `_u` call keeps the order of the plain call. Each real input becomes a `rm_measured`. Each result becomes a `rm_measured_out` pointer: one for a single result, `out_l1`, `out_l2` and `out_l3` for the L-moments, and three pointers named as in the plain gradient call for a return level gradient. The error detail stays last.
- A `_propagate` call takes `value` and `std_dev` arrays in plain order, a row-major `correlation` matrix or NULL (NULL means no link between inputs), the output pointers, a row-major `out_grad` or NULL, and the detail. `out_grad` has one row for each output and one column for each input, also for an exact input.
- Status 0 with note kind 1 is a warning near a limit or a seam. An output with note kind 2 has NaN `value` and `std_dev`; the detail then gives the output name in `field` and the reason in `reason`, and the other outputs stay valid. If no output is available, the call returns kind 2 and writes no output.
- A call that fails writes no output. A nominal input outside its range gives the same error as the plain call. A bad `std_dev` names `std_dev`.

## Number types

- `double` is the type for `rm_extreme_<function>`. `float` is the type for `rm_extreme_<function>_f32`, including sample values, covariance values and output fields.
- `size_t` is the type of `data_len`, `run` and `k`.
- `rm_extreme_params` has `double loc`, `scale`, `shape`. `rm_extreme_params_f32` has `float` fields. A GPD fit returns the threshold as `loc`.
- `rm_extreme_l_moments` has `double l1`, `l2`, `l3`, `t3`. `l1` is the L-location and `l2` the L-scale (data units). `l3` is the third L-moment (data units). `t3 = l3 / l2` has no unit. `rm_extreme_l_moments_f32` has `float` fields.
- Shape is `xi` of Coles. A positive shape gives a heavy upper tail. For scipy, `genextreme` uses `c = -xi` and `genpareto` uses `c = xi`.
- The library has no unit of its own. Sample values, `x`, `loc`, `scale`, thresholds, levels and return levels use the data unit. Probabilities, shape, return periods and rates have no unit.

## Accuracy

The library was compared with independent values. The reference values came from the mpmath library at 60 digits, and from scipy and numpy for part of the functions. The comparison has 5,918 value rows for `double` and 5,737 value rows for `float`. Each expected error was also checked.
For each function the check divides the error by machine epsilon and by a condition scale, and it has a limit for that number. The largest ratio of the error to its limit was 0.253 (`gev_l_moments`, f64). A ratio above 1 would be a fault.
These are measured results, not bounds for all inputs. The [validation report](https://github.com/ricemath/ricemath-extreme/blob/main/docs/validation-report.json) has every row. Each successful C result has the bits of the Rust result at the same precision.

## Release notes

The C library has no release of its own. It is in no package registry. It wraps the Rust crate `ricemath-extreme`.

- Not released yet: the C library `capi/` with a static library, a shared library, a library for programs without the standard library, error codes with details, a header file, and the functions in `double` and `float`. Build it from a checkout.
- Rust crate 0.1.1 (2026-12-08): maintenance release. The functions stay the same as in 0.1.0.
- Rust crate 0.1.0 (2026-12-08): first release. All functions work with `f32` and `f64` numbers. Values for a shape near 0 stay exact.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-extreme/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-extreme/issues).

## Technical notes

`capi/` is a thin layer over the Rust crate: it has no formula of its own. The C boundary uses `unsafe`; the Rust statistics crate forbids unsafe code. The header is generated by `python3 -I tools/gen_capi.py`; the gate checks it with `--check`.

### Names, arguments and outputs

`rm_extreme_<function>` uses `double` (Rust f64); the `_f32` suffix uses `float`
(Rust f32), including sample elements, covariance elements and output fields.
For samples, `data` and `data_len` come first, followed by the numeric arguments
in Rust signature order, then `out`, then `detail`.
A gradient has three named output pointers in place of `out`.
A variance takes `cov` immediately before `out`. Every fallible function ends
with `rm_extreme_error_detail *detail`, which may be `NULL`.

`rm_extreme_params` has `double loc`, `scale`, `shape`; `rm_extreme_params_f32`
has the same fields as `float`. A GPD fit returns the known threshold as `loc`.
`rm_extreme_l_moments` has `double l1`, `l2`, `l3`, `t3`, with `float` fields
in `rm_extreme_l_moments_f32`. `l1` is L-location, `l2` L-scale, `l3` the third
L-moment (all in data units); `t3 = l3 / l2` is unitless L-skewness.

The table lists the original 31 functions by Rust module. Names omit `rm_extreme_` and
the optional `_f32`. Arguments omit output pointers and the final `detail`.
Unless a struct or gradient is named, `*out` is a scalar at the selected precision.

| Module | Function | Input arguments, in order | Output |
|---|---|---|---|
| `gev` | `gev_pdf` | x, loc, scale, shape | density |
| `gev` | `gev_ln_pdf` | x, loc, scale, shape | natural log density |
| `gev` | `gev_cdf` | x, loc, scale, shape | P(X <= x) |
| `gev` | `gev_sf` | x, loc, scale, shape | P(X > x) |
| `gev` | `gev_quantile` | p, loc, scale, shape | quantile at p |
| `gpd` | `gpd_pdf` | x, loc, scale, shape | density |
| `gpd` | `gpd_ln_pdf` | x, loc, scale, shape | natural log density |
| `gpd` | `gpd_cdf` | x, loc, scale, shape | P(X <= x) |
| `gpd` | `gpd_sf` | x, loc, scale, shape | P(X > x) |
| `gpd` | `gpd_quantile` | p, loc, scale, shape | quantile at p |
| `moments` | `gev_mean` | loc, scale, shape | mean |
| `moments` | `gev_variance` | loc, scale, shape | variance |
| `moments` | `gpd_mean` | loc, scale, shape | mean |
| `moments` | `gpd_variance` | loc, scale, shape | variance |
| `lmoments` | `gev_l_moments` | loc, scale, shape | l_moments struct |
| `lmoments` | `gpd_l_moments` | loc, scale, shape | l_moments struct |
| `sample` | `sample_l_moments` | data, data_len | l_moments struct |
| `pwm_fit` | `gev_fit_pwm` | data, data_len | params struct |
| `pwm_fit` | `gpd_fit_pwm` | data, data_len, threshold | params struct |
| `gev_mle` | `gev_fit_mle` | data, data_len | params struct |
| `gpd_mle` | `gpd_fit_mle` | data, data_len, threshold | params struct |
| `likelihood` | `gev_log_likelihood` | data, data_len, loc, scale, shape | sum of log densities |
| `likelihood` | `gpd_log_likelihood` | data, data_len, threshold, scale, shape | sum of log densities |
| `threshold` | `mean_excess` | data, data_len, threshold | mean of x - threshold for x > threshold |
| `threshold` | `gpd_mean_excess` | level, threshold, scale, shape | conditional mean excess above level |
| `return_level` | `gev_return_level` | period, loc, scale, shape | level with exceedance probability 1 / period per block |
| `return_level` | `gpd_return_level` | period, rate, threshold, scale, shape | level with exceedance probability 1 / period per observation |
| `return_level` | `gev_return_level_gradient` | period, loc, scale, shape | out_loc, out_scale, out_shape |
| `return_level` | `gpd_return_level_gradient` | period, rate, threshold, scale, shape | out_rate, out_scale, out_shape |
| `return_level` | `gev_return_level_variance` | period, loc, scale, shape, cov | delta-method variance |
| `return_level` | `gpd_return_level_variance` | period, rate, threshold, scale, shape, cov | delta-method variance |

Additional exports use the same precision suffix and final detail pointer:

| Module | Function | Input arguments, in order | Output |
|---|---|---|---|
| `lmoments` | `gev_l_kurtosis`, `gpd_l_kurtosis` | shape | scalar |
| `return_level` | `gev_return_period` | level, loc, scale, shape | scalar |
| `return_level` | `gpd_return_period` | level, rate, threshold, scale, shape | scalar |
| `return_level` | `gev_return_level_interval` | period, loc, scale, shape, cov, z | 2 values: lower, upper |
| `return_level` | `gpd_return_level_interval` | period, rate, threshold, scale, shape, cov, z | 2 values: lower, upper |
| `threshold` | `runs_cluster_count` | data, data_len, threshold, run | size_t count |
| `threshold` | `runs_extremal_index` | data, data_len, threshold, run | scalar |
| `threshold` | `intervals_extremal_index` | data, data_len, threshold | scalar |
| `threshold` | `hill_estimator`, `moment_estimator`, `pickands_estimator` | data, data_len, k | scalar |

`run` and `k` are `size_t` in both precisions. Tail estimators require ascending data;
runs and intervals use time order. Interval `out` provides two writable elements.

`cov` points to 9 finite values, row by row, in the order `loc, scale, shape`
for GEV or `rate, scale, shape` for GPD. The matrix must be symmetric; an invalid
element identifies `cov`. A negative computed variance gives kind 2 (`no_value`).
GEV gradient components are partial derivatives with respect to `loc`, `scale`,
`shape`, in that order (unitless, unitless, data units).
GPD components are with respect to `rate`, `scale`, `shape`, holding threshold
fixed (data units, unitless, data units).

### Samples and pointer rules

A null `data` is an error even when `data_len` is 0. An empty sample uses a
nonnull pointer with `data_len` 0; the core then checks its required sample size.
The library does not sort or copy samples. Sample L-moments and PWM fits require
ascending data; maximum likelihood, log-likelihood and mean excess accept any order.

The first null required pointer in C parameter order returns kind 4 and its
position, before any other check. Optional `detail` is exempt.
Nonnull inputs must be aligned and readable for their stated lengths throughout
the call. Each output must be aligned, writable and exclusively accessible.
Input and output storage must not overlap. Gradient outputs must not overlap
each other. `cov` must provide all 9 elements.
On success all result outputs are written; on error none are changed.
Gradient components are written all together or not at all. The detail struct
is written after the core call and result outputs, before the return code.

### Codes and caller-owned error details

Every fallible function returns `int32_t`: 0 on success, otherwise
`kind + 256 * (position + 1)`, or the kind alone when no parameter applies.
`position` is the zero-based place in the C parameter list: numeric inputs,
lengths and output pointers all count.
For example, `rm_extreme_gev_cdf(x, loc, -1, shape, &out, &detail)` identifies
`scale` at position 2: `1 + 256 * (2 + 1) = 769`.

| Kind | Name |
|---|---|
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `no_value` |
| 3 | `no_convergence` |
| 4 | `null_pointer` |
| 5 | `panic` |
| 6 | `unknown_error` |

`rm_extreme_error_kind(code)` extracts the kind.
`rm_extreme_error_kind_name(code)` takes the **full code** and returns a static
NUL-terminated name. `rm_extreme_version(void)` returns a static NUL-terminated
core version string. Do not free these strings. These three functions have no
`detail` argument.

Each core error name identifies a C parameter; `data` identifies the pointer,
also for a bad sample element. `field` holds the core name, while the code
identifies the C argument position. Errors without a field have an empty name.
With `std`, a caught panic gives kind 5; without `std` there is no unwinding.

`rm_extreme_error_detail` is shared by both precisions. Its size is 208 bytes;
the field layout is:

| Offset (bytes) | Field | C type | Meaning |
|---|---|---|---|
| 0 | code | int32_t | full result code |
| 4 | set | uint32_t | bits for valid numeric fields |
| 8 | expected | uint64_t | expected count |
| 16 | found | uint64_t | observed count |
| 24 | index | uint64_t | observed index |
| 32 | expected_value | double | expected value |
| 40 | found_value | double | observed value |
| 48 | field | char[32] | NUL-terminated core field name |
| 80 | reason | char[128] | NUL-terminated core reason |

The `set` bits are `RM_EXTREME_DETAIL_EXPECTED` (1), `RM_EXTREME_DETAIL_FOUND` (2),
`RM_EXTREME_DETAIL_INDEX` (4), `RM_EXTREME_DETAIL_EXPECTED_VALUE` (8) and
`RM_EXTREME_DETAIL_FOUND_VALUE` (16). Read a numeric field only when its bit is
set. The library currently sets none, because core errors hold no number.
Texts are UTF-8, truncated at character boundaries to 31 and 127 bytes.
The reason is empty for an unknown core error kind.

`detail` may be null. Otherwise it points to one aligned, writable struct,
which is written in full on every call and is all zero on success.
Each call in progress needs its own struct, with no overlap with another argument.
The reason and core name cross only in the caller's struct; the library stores nothing.

The library is stateless: no `last_error` function, no stored state, no allocation.
A caller that changes threads between calls, such as .NET async code or Java
virtual threads, cannot get another call's error. Calls with different outputs
and separate detail structs can run at the same time.

### no_std static library

Install the target as a toolchain setup step, then build:

```sh
cargo rustc --release -p ricemath-extreme-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

This produces `target/thumbv7em-none-eabihf/release/libricemath_extreme_capi.a`.
Use the same header and link it into firmware without `-ldl -lpthread -lm`.
The panic handler loops forever. Firmware must link only one Rust static library.
The gate builds this library when the target is installed and always compiles
the no_std code on the host.



Not in this language: gev_pdf_u gev_pdf_propagate gev_ln_pdf_u gev_ln_pdf_propagate gev_cdf_u gev_cdf_propagate gev_sf_u gev_sf_propagate gev_quantile_u gev_quantile_propagate gev_mean_u gev_mean_propagate gev_variance_u gev_variance_propagate gpd_pdf_u gpd_pdf_propagate gpd_ln_pdf_u gpd_ln_pdf_propagate gpd_cdf_u gpd_cdf_propagate gpd_sf_u gpd_sf_propagate gpd_quantile_u gpd_quantile_propagate gpd_mean_u gpd_mean_propagate gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_level_propagate gev_return_level_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gpd_mean_excess_propagate gpd_mean_excess_u gpd_return_level_propagate gpd_return_level_u gpd_return_period_propagate gpd_return_period_u gpd_variance_propagate gpd_variance_u gev_return_level_gradient_u gev_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_level_gradient_propagate

## Numbers with an uncertainty

The plain calls above need no new header and no new argument. To carry an uncertainty, include `ricemath_extreme_uncertain.h` and use the measured form of the same call. The two calls side by side:

| Plain call | Measured call |
|---|---|
| `rm_extreme_gev_quantile(0.99, 10.0, 2.0, 0.1, &out, NULL)` | `rm_extreme_gev_quantile_u(p, loc, scale, shape, &out, &detail)` |
| `double out` | `rm_measured_out out` with `value`, `std_dev` and `note` |

- Each `std_dev` is one standard deviation, in the unit of its value. A temperature difference is a value in its own right: give its own deviation, not the deviation of two temperatures.
- Inputs are exact when `std_dev` is 0. All deviations 0 give `std_dev` 0 in the output.
- Status 0 does not mean that `note` is 0. Inspect `note` after each success. A `near_limit` result (kind 1) is valid and its numbers can be used. An `unavailable` output (kind 2) has NaN `value` and `std_dev`. Use `rm_extreme_note_text` to print the note.
- A bad `std_dev` is an error and the call does not write the output.

<!-- c-example -->
```c
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_extreme_uncertain.h"

int main(void)
{
    const rm_measured p = { 0.99, 0.0 };
    const rm_measured loc = { 10.0, 0.5 };
    const rm_measured scale = { 2.0, 0.1 };
    const rm_measured shape = { 0.1, 0.02 };
    const double value[4] = { 0.99, 10.0, 2.0, 0.1 };
    const double sd[4] = { 0.0, 0.5, 0.1, 0.02 };
    double plain;
    double grad[4];
    rm_measured_out measured;
    rm_measured_out linked;
    rm_extreme_error_detail detail;
    int32_t code;

    code = rm_extreme_gev_quantile(0.99, 10.0, 2.0, 0.1, &plain, NULL);
    if (code != 0) {
        return 1;
    }
    printf("plain: %.6f\n", plain);
    code = rm_extreme_gev_quantile_u(p, loc, scale, shape, &measured, &detail);
    if (code != 0) {
        return 1;
    }
    printf("measured: %.6f +- %.6f\n", measured.value, measured.std_dev);
    printf("note: %" PRId32 " (%s)\n", measured.note, rm_extreme_note_text(measured.note));
    if (measured.note != 0) {
        printf("check the note before you use the result\n");
    }
    code = rm_extreme_gev_quantile_propagate(value, sd, NULL, &linked, grad, &detail);
    if (code != 0) {
        return 1;
    }
    printf("propagate: %.6f +- %.6f\n", linked.value, linked.std_dev);
    printf("gradient: %.6f %.6f %.6f %.6f\n", grad[0], grad[1], grad[2], grad[3]);
    code = rm_extreme_gev_quantile_u(p, loc, scale, (rm_measured){ 0.1, -1.0 }, &measured, &detail);
    printf("bad std_dev: kind=%" PRId32 " field=%s\n", rm_extreme_error_kind(code), detail.field);
    return 0;
}
```

Output:

```text
plain: 21.681952
measured: 21.681952 +- 0.962168
note: 0 (no issue)
propagate: 21.681952 +- 0.962168
gradient: 318.416943 1.000000 5.840976 28.922184
bad std_dev: kind=7 field=std_dev
```

The last form is the lower-level one. `rm_extreme_gev_quantile_propagate` takes plain arrays of values and deviations, an optional row-major `correlation` matrix (NULL means no link between inputs) and an optional `out_grad` with one row for each output and one column for each input. The output pointers are `rm_measured_out`, as for the `_u` call, and the `note` rules are the same.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
