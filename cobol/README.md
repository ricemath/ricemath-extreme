# ricemath-extreme for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-extreme/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-extreme/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-extreme/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-extreme/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-extreme/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-extreme/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-extreme/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-extreme/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-extreme/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-extreme/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-extreme/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-extreme/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-extreme/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-extreme/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-extreme/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-extreme/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-extreme/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-extreme/blob/main/vb/README.md)

## What the library does

Some events are rare but large: a flood, a storm gust, a day of heavy rain.
This library fits a curve to your measured data.
Then it uses the curve to give you numbers about the rare events, such as the 100-year flood.
COBOL calls the C library with `CALL ... USING BY VALUE ... BY REFERENCE`.
The copybooks in `cobol/copy/` give the status codes, the error detail and the result layouts.

[Source folder](https://github.com/ricemath/ricemath-extreme/tree/main/cobol)

## Install

You need GnuCOBOL 3 or later (`cobc`), and Rust with `cargo`.
First get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-extreme
cd ricemath-extreme
cargo build --release -p ricemath-extreme-capi
```

Then tell the compiler and the system where the C library is, build the example and run it:

```sh
export LIBRARY_PATH="$PWD/target/release"
export LD_LIBRARY_PATH="$PWD/target/release"
cobc -x -free -I cobol/copy -o quickstart cobol/example/quickstart.cob -lricemath_extreme_capi
./quickstart
```

In your own program, write `copy rmconst.` and `copy rmdetail.` in `working-storage section`.
Build it with `-I` and the path of the `cobol/copy` folder.

## Example

This program calculates the level that one block in 100 passes.
If each block is one year, this is the 100-year level.
It checks the result: the chance to pass this level is 1 in 100.
Then it makes a mistake on purpose, to show an error.

<!-- source of cobol/example/quickstart.cob -->
```cobol
identification division.
program-id. quickstart.
data division.
working-storage section.
copy rmconst.
copy rmdetail.
01 loc comp-2 value 10.
01 scale comp-2 value 2.
01 shape comp-2 value 0.1.
01 period comp-2 value 100.
01 level comp-2.
01 chance comp-2.
01 bad-scale comp-2 value -2.
01 x comp-2 value 12.
01 rc binary-long.
01 ptr usage pointer.
01 shown pic -(5)9.9(6).
01 kind-word pic x(32).
01 field-word pic x(32).
linkage section.
01 name-txt pic x(64).

procedure division.
main.
    *> The level that one block in 100 passes, then the chance to pass it.
    call "rm_extreme_gev_return_level" using by value period loc scale shape
        by reference level rm-extreme-error-detail returning rc
    end-call
    if rc not = RM-EXTREME-OK
        display "return level failed"
        stop run returning 1
    end-if
    call "rm_extreme_gev_sf" using by value level loc scale shape
        by reference chance rm-extreme-error-detail returning rc
    end-call
    if rc not = RM-EXTREME-OK
        display "exceedance probability failed"
        stop run returning 1
    end-if
    move level to shown
    display "return level:" shown
    move chance to shown
    display "exceedance probability:" shown

    *> A scale below 0 is an error. The program goes on.
    call "rm_extreme_gev_cdf" using by value x loc bad-scale shape
        by reference chance rm-extreme-error-detail returning rc
    end-call
    call "rm_extreme_error_kind_name" using by value rc returning ptr end-call
    set address of name-txt to ptr
    *> The name ends with a NUL byte: keep the text before it.
    unstring name-txt delimited by low-value into kind-word end-unstring
    display "error: " function trim(kind-word trailing)
    unstring rm-detail-field delimited by low-value into field-word end-unstring
    display "field: " function trim(field-word trailing)
    stop run returning 0.

end program quickstart.
```

Output:

<!-- expected output of cobol/example/quickstart.cob -->
```text
return level:    21.681952
exceedance probability:     0.010000
error: invalid_input
field: scale
```

## How to read an error

Each call returns a status number in `rc`. It is `RM-EXTREME-OK` (0) when the call works.
When a call fails, the program goes on. It does not stop.
The number outputs of a failed call are NaN. Always test `rc` before you use a result.

- `RM-EXTREME-INVALID-INPUT` (1): an input is wrong. The detail names it.
- `RM-EXTREME-NO-VALUE` (2): the answer does not exist for these inputs.
- `RM-EXTREME-NO-CONVERGENCE` (3): the fit did not settle.
- `RM-EXTREME-NULL-POINTER` (4), `RM-EXTREME-PANIC` (5), `RM-EXTREME-UNKNOWN-ERROR` (6).
- `CALL "rm_extreme_error_kind_name" USING BY VALUE rc RETURNING ptr` gives the kind as text.
  Use `SET ADDRESS OF name-txt TO ptr`. The text ends with a NUL byte.
- Pass `rm-extreme-error-detail` (from `rmdetail`) as the last argument to learn more.
  `rm-detail-field` names the input that is wrong. `rm-detail-reason` says why.

## Functions

The shape follows Coles: a positive shape gives a heavy upper tail.
Data, levels, locations, scales and thresholds have the unit of your data.
Probability, shape and rate have no unit.
GEV periods count blocks. GPD periods count observations.

Numbers are `COMP-2` (a double). A count is an unsigned 64-bit number, `BINARY-DOUBLE UNSIGNED`.
A sample is a table of `COMP-2` that you pass by reference, with its count by value.
Each function also has an `_f32` form with `COMP-1` numbers, for example `rm_extreme_gev_cdf_f32`.
A function with several results fills a group: `rm-params` has `loc`, `scale` and `shape`;
`rm-l-moments` has `l1`, `l2`, `l3` and `t3` (copy `rmparams` and `rmlmom`).
Write names longer than 31 characters as literals in `CALL`.
### `gev_pdf`

`CALL "rm_extreme_gev_pdf" USING BY VALUE x loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_pdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how tightly the probability packs near a value. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 beyond the end of the curve.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when the result is too large for the number type.

### `gev_ln_pdf`

`CALL "rm_extreme_gev_ln_pdf" USING BY VALUE x loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_ln_pdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

### `gev_cdf`

`CALL "rm_extreme_gev_cdf" USING BY VALUE x loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_cdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the chance that a block maximum is at most a value. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gev_sf`

`CALL "rm_extreme_gev_sf" USING BY VALUE x loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_sf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the chance that a block maximum is above a value. Use it to find how likely a flood is to pass a level.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gev_quantile`

`CALL "rm_extreme_gev_quantile" USING BY VALUE p loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_quantile(p, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that a block maximum stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when the curve has no end at that `p`: `p` of 0 with a shape of 0 or below, and `p` of 1 with a shape of 0 or above.

### `gpd_pdf`

`CALL "rm_extreme_gpd_pdf" USING BY VALUE x loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_pdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how tightly the probability packs near a value above the threshold. Use it to draw the curve.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The density, in 1 / (data unit). It is 0 below `loc` and beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gpd_ln_pdf`

`CALL "rm_extreme_gpd_ln_pdf" USING BY VALUE x loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_ln_pdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Gives the natural logarithm of the density at a value. Use it when you add up the scores of many values.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The log of the density (no unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `x` is outside the range of the curve, because the density is 0 there.

### `gpd_cdf`

`CALL "rm_extreme_gpd_cdf" USING BY VALUE x loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_cdf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the chance that a value above the threshold is at most `x`. Use it to find how likely a level is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 0 below `loc` and 1 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gpd_sf`

`CALL "rm_extreme_gpd_sf" USING BY VALUE x loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_sf(x, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the chance that a value above the threshold is also above `x`. Use it to find how likely an excess is.

**Inputs:**
- `x` (data unit): the value to look at. Finite.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** A probability from 0 to 1. It is 1 below `loc` and 0 beyond the top limit.

**It fails when:** An input is not finite, or `scale` is 0 or below.

### `gpd_quantile`

`CALL "rm_extreme_gpd_quantile" USING BY VALUE p loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_quantile(p, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you which value has a given cumulative probability. Use it to go from a chance back to a level.

**Inputs:**
- `p` (no unit): the cumulative probability. From 0 to 1, with 0 and 1 allowed.
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The value (data unit) that an excess stays below with probability `p`.

**It fails when:** `p` is not from 0 to 1, or another input is not finite, or `scale` is 0 or below. It also fails when `p` is 1 and the curve has no top limit (shape of 0 or above).

### `gev_mean`

`CALL "rm_extreme_gev_mean" USING BY VALUE loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_mean(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the average value of a GEV curve. Use it to see where the block maxima sit on average.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

### `gev_variance`

`CALL "rm_extreme_gev_variance" USING BY VALUE loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_variance(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how much a GEV curve spreads. A large variance means that block maxima differ a lot from year to year.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

### `gpd_mean`

`CALL "rm_extreme_gpd_mean" USING BY VALUE loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_mean(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the average value of a GPD curve. Use it to see the typical size of values above the threshold.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The mean (data unit).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the mean is then infinite.

### `gpd_variance`

`CALL "rm_extreme_gpd_variance" USING BY VALUE loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_variance(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how much a GPD curve spreads. A large variance means that the excesses differ a lot from each other.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1/2.

**Result:** The variance (data unit squared).

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1/2 or above, because the variance is then infinite.

### `gev_l_moments`

`CALL "rm_extreme_gev_l_moments" USING BY VALUE loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_l_moments(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the L-moments of a GEV curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

### `gpd_l_moments`

`CALL "rm_extreme_gpd_l_moments" USING BY VALUE loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_l_moments(loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you the L-moments of a GPD curve. Use it to compare a curve with the L-moments of your data.

**Inputs:**
- `loc` (data unit): the threshold. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The four L-moment fields, in data units except `t3`.

**It fails when:** An input is not finite, or `scale` is 0 or below. It also fails when `shape` is 1 or above, because the L-moments are then infinite.

### `sample_l_moments`

`CALL "rm_extreme_sample_l_moments" USING BY REFERENCE data BY VALUE data-len BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call sample_l_moments(data, out, status [, detail])`

**In plain words:** Tells you the L-moments of your own data. Use it as a first look at a sample, before you fit a curve.

**Inputs:**
- `data` (data unit): your sample, in ascending order. At least 3 values, all finite.

**Result:** The four L-moment fields.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when all values are equal.

### `gev_fit_pwm`

`CALL "rm_extreme_gev_fit_pwm" USING BY REFERENCE data BY VALUE data-len BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_fit_pwm(data, out, status [, detail])`

**In plain words:** Finds the GEV curve that suits your block maxima. It is quick and stable, and it works well for small samples.

**Inputs:**
- `data` (data unit): your block maxima, in ascending order. At least 3 values, all finite.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values, has a value that is not finite, or is not in ascending order. It also fails when the spread of the data is 0, or when the fit has no solution.

### `gpd_fit_pwm`

`CALL "rm_extreme_gpd_fit_pwm" USING BY REFERENCE data BY VALUE data-len threshold BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_fit_pwm(data, threshold, out, status [, detail])`

**In plain words:** Finds the GPD curve that suits the values above a threshold. It is quick and stable.

**Inputs:**
- `data` (data unit): your values, in ascending order. At least 3 values, all finite and all at least the threshold.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values, has a value that is not finite or is not in ascending order, or a value is below the threshold. It also fails when the spread of the excesses is 0, or when the fitted shape is 1 or above.

### `gev_fit_mle`

`CALL "rm_extreme_gev_fit_mle" USING BY REFERENCE data BY VALUE data-len BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_fit_mle(data, out, status [, detail])`

**In plain words:** Finds the GEV curve that gets the best likelihood score on your block maxima. Use it when you have enough data and want the best fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 3 values, all finite, not all equal.

**Result:** The fitted `loc`, `scale` and `shape`.

**It fails when:** `data` has fewer than 3 values or has a value that is not finite. It also fails when all values are equal, or when the search does not converge.

### `gpd_fit_mle`

`CALL "rm_extreme_gpd_fit_mle" USING BY REFERENCE data BY VALUE data-len threshold BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_fit_mle(data, threshold, out, status [, detail])`

**In plain words:** Finds the GPD curve that gets the best likelihood score on the values above a threshold.

**Inputs:**
- `data` (data unit): your values, in any order. At least 3 values, all finite and all at least the threshold, not all equal.
- `threshold` (data unit): the high value that you chose. Finite.

**Result:** The fitted `loc` (equal to the threshold), `scale` and `shape`.

**It fails when:** `threshold` is not finite, `data` has fewer than 3 values or has a value that is not finite, or a value is below the threshold. It also fails when all values are equal, or when the search does not converge.

### `gev_log_likelihood`

`CALL "rm_extreme_gev_log_likelihood" USING BY REFERENCE data BY VALUE data-len loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_log_likelihood(data, loc, scale, shape, out, status [, detail])`

**In plain words:** Scores how well a GEV curve fits your block maxima. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your block maxima, in any order. At least 1 value, all finite.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is outside the range of the curve.

### `gpd_log_likelihood`

`CALL "rm_extreme_gpd_log_likelihood" USING BY REFERENCE data BY VALUE data-len threshold scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_log_likelihood(data, threshold, scale, shape, out, status [, detail])`

**In plain words:** Scores how well a GPD curve fits your values above a threshold. A higher score is a better fit.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite and all inside the range of the curve.
- `threshold` (data unit): the high value that you chose. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The score (no unit).

**It fails when:** `data` is empty or has a value that is not finite, or a curve number is not valid. It also fails when a value is below the threshold or beyond the top limit of the curve.

### `gev_return_level`

`CALL "rm_extreme_gev_return_level" USING BY VALUE period loc scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gev_return_level(period, loc, scale, shape, out, status [, detail])`

**In plain words:** Tells you how high a level is that a block maximum passes once in a given number of blocks. Use it for questions such as "the 100-year flood".

**Inputs:**
- `period` (number of blocks, such as years): finite, above 1.
- `loc` (data unit): where the curve sits. Finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** `period` is not finite or is 1 or below, or a curve number is not valid. It also fails when the result is too large for the number type.

### `gpd_return_level`

`CALL "rm_extreme_gpd_return_level" USING BY VALUE period rate threshold scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_return_level(period, rate, threshold, scale, shape, out, status [, detail])`

**In plain words:** Tells you how high a level is that your data pass once in a given number of observations. Use it when you work with values above a threshold.

**Inputs:**
- `period` (number of observations): finite, above 0.
- `rate` (no unit): the share of observations above the threshold. Finite, above 0, at most 1.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite.

**Result:** The return level (data unit).

**It fails when:** An input is not valid. It also fails when `period` times `rate` is below 1, because the level would be below the threshold.

### `mean_excess`

`CALL "rm_extreme_mean_excess" USING BY REFERENCE data BY VALUE data-len threshold BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call mean_excess(data, threshold, out, status [, detail])`

**In plain words:** Tells you the average distance of your values above a threshold. Try it with several thresholds to see where the tail starts.

**Inputs:**
- `data` (data unit): your values, in any order. At least 1 value, all finite.
- `threshold` (data unit): finite.

**Result:** The average excess (data unit).

**It fails when:** `data` is empty or has a value that is not finite, or `threshold` is not finite. It also fails when no value is above the threshold.

### `gpd_mean_excess`

`CALL "rm_extreme_gpd_mean_excess" USING BY VALUE level threshold scale shape BY REFERENCE out rm-extreme-error-detail RETURNING rc`

`call gpd_mean_excess(level, threshold, scale, shape, out, status [, detail])`

**In plain words:** Tells you the average distance above a level for a GPD curve. Compare it with `mean_excess` of your data to check the fit.

**Inputs:**
- `level` (data unit): finite, at least the threshold.
- `threshold` (data unit): finite.
- `scale` (data unit): how wide the curve is. Finite, above 0.
- `shape` (no unit): how heavy the tail is. Finite, below 1.

**Result:** The average excess (data unit).

**It fails when:** An input is not finite, `scale` is 0 or below, or `level` is below `threshold`. It also fails when `shape` is 1 or above, or when the curve has no values above `level`.

## Uncertainty

An uncertain call is an addition. A plain call keeps its call, its result bits, its status and its
speed: nothing in this section changes it, and a program that does not copy `rmuncert` does not
depend on it.

Copy `rmuncert`. For each in-scope function it has an entry that ends in `-U`, for example
`RM-GEV-RETURN-LEVEL-U`. Each entry holds, in plain argument order, the `-VALUES`, their `-STD-DEVS`,
a row-major `-CORRELATION`, the output `-OUT-VALUE`, `-OUT-STD-DEV` and `-OUT-NOTE`, the `-GRADIENT`
(one number per input) and the input `-NAME` table. The call is the C `_propagate` function. Its
arrays are passed by reference. `OMITTED` is the null correlation: the inputs are independent.
The values and deviations are in the same units as the plain call.

```cobol
call "rm_extreme_gev_return_level_propagate" using
    by reference rm-gev-return-level-u-values rm-gev-return-level-u-std-devs
    omitted rm-gev-return-level-u-out rm-gev-return-level-u-gradient
    rm-extreme-error-detail returning rc
end-call
```

A negative, infinite or NaN deviation gives status 7 (`RM-EXTREME-INVALID-STD-DEV`) and the field
`std_dev`; nothing is written. A note is 0 or `kind + 256 * (input position + 1)`; kind 1 is
`near_limit` (the result is complete and the status is 0), kind 2 is unavailable. Get the note
text with `CALL "rm_extreme_note_text" USING BY VALUE note RETURNING ptr` and
`SET ADDRESS OF text TO ptr`; the text is static and ends with a NUL. To name the input, call again
with one deviation at a time, as in the example `cobol/example/uncertain.cob`. Its output:

```text
return level:    21.681952
std_dev:     1.925074
d/d loc:     1.000000
note: +0000000000
note text: near_limit: input 2
near_limit input: scale
error field: std_dev
```

### `gev_pdf_u`

The group `RM-GEV-PDF-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gev_pdf_propagate`.

**In plain words:** Same as [gev_pdf](#gev_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gev_pdf_propagate`

`CALL "rm_extreme_gev_pdf_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gev_pdf_u](#gev_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gev_ln_pdf_u`

The group `RM-GEV-LN-PDF-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gev_ln_pdf_propagate`.

**In plain words:** Same as [gev_ln_pdf](#gev_ln_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gev_ln_pdf_propagate`

`CALL "rm_extreme_gev_ln_pdf_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gev_ln_pdf_u](#gev_ln_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gev_cdf_u`

The group `RM-GEV-CDF-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gev_cdf_propagate`.

**In plain words:** Same as [gev_cdf](#gev_cdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gev_cdf_propagate`

`CALL "rm_extreme_gev_cdf_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gev_cdf_u](#gev_cdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gev_sf_u`

The group `RM-GEV-SF-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gev_sf_propagate`.

**In plain words:** Same as [gev_sf](#gev_sf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gev_sf_propagate`

`CALL "rm_extreme_gev_sf_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gev_sf_u](#gev_sf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gev_quantile_u`

The group `RM-GEV-QUANTILE-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gev_quantile_propagate`.

**In plain words:** Same as [gev_quantile](#gev_quantile), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gev_quantile_propagate`

`CALL "rm_extreme_gev_quantile_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gev_quantile_u](#gev_quantile_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gev_mean_u`

The group `RM-GEV-MEAN-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gev_mean_propagate`.

**In plain words:** Same as [gev_mean](#gev_mean), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gev_mean_propagate`

`CALL "rm_extreme_gev_mean_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gev_mean_u](#gev_mean_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gev_variance_u`

The group `RM-GEV-VARIANCE-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gev_variance_propagate`.

**In plain words:** Same as [gev_variance](#gev_variance), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gev_variance_propagate`

`CALL "rm_extreme_gev_variance_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gev_variance_u](#gev_variance_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gpd_pdf_u`

The group `RM-GPD-PDF-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gpd_pdf_propagate`.

**In plain words:** Same as [gpd_pdf](#gpd_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gpd_pdf_propagate`

`CALL "rm_extreme_gpd_pdf_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gpd_pdf_u](#gpd_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gpd_ln_pdf_u`

The group `RM-GPD-LN-PDF-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gpd_ln_pdf_propagate`.

**In plain words:** Same as [gpd_ln_pdf](#gpd_ln_pdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gpd_ln_pdf_propagate`

`CALL "rm_extreme_gpd_ln_pdf_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gpd_ln_pdf_u](#gpd_ln_pdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gpd_cdf_u`

The group `RM-GPD-CDF-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gpd_cdf_propagate`.

**In plain words:** Same as [gpd_cdf](#gpd_cdf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gpd_cdf_propagate`

`CALL "rm_extreme_gpd_cdf_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gpd_cdf_u](#gpd_cdf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gpd_sf_u`

The group `RM-GPD-SF-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gpd_sf_propagate`.

**In plain words:** Same as [gpd_sf](#gpd_sf), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gpd_sf_propagate`

`CALL "rm_extreme_gpd_sf_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gpd_sf_u](#gpd_sf_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gpd_quantile_u`

The group `RM-GPD-QUANTILE-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gpd_quantile_propagate`.

**In plain words:** Same as [gpd_quantile](#gpd_quantile), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gpd_quantile_propagate`

`CALL "rm_extreme_gpd_quantile_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gpd_quantile_u](#gpd_quantile_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gpd_mean_u`

The group `RM-GPD-MEAN-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gpd_mean_propagate`.

**In plain words:** Same as [gpd_mean](#gpd_mean), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gpd_mean_propagate`

`CALL "rm_extreme_gpd_mean_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gpd_mean_u](#gpd_mean_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gev_return_level_propagate`

`CALL "rm_extreme_gev_return_level_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gev_return_level_u](#gev_return_level_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gev_return_level_u`

The group `RM-GEV-RETURN-LEVEL-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gev_return_level_propagate`.

**In plain words:** Same as [gev_return_level](#gev_return_level), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gpd_mean_excess_propagate`

`CALL "rm_extreme_gpd_mean_excess_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gpd_mean_excess_u](#gpd_mean_excess_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gpd_mean_excess_u`

The group `RM-GPD-MEAN-EXCESS-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gpd_mean_excess_propagate`.

**In plain words:** Same as [gpd_mean_excess](#gpd_mean_excess), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gpd_return_level_propagate`

`CALL "rm_extreme_gpd_return_level_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gpd_return_level_u](#gpd_return_level_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gpd_return_level_u`

The group `RM-GPD-RETURN-LEVEL-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gpd_return_level_propagate`.

**In plain words:** Same as [gpd_return_level](#gpd_return_level), but each input comes with its `std_dev` and the answer also tells you how sure it is.

### `gpd_variance_propagate`

`CALL "rm_extreme_gpd_variance_propagate" USING BY REFERENCE values std-devs correlation out gradient rm-extreme-error-detail RETURNING rc`

**In plain words:** Same as [gpd_variance_u](#gpd_variance_u), but it takes arrays of values and standard deviations and an optional correlation matrix, and it also returns the gradient.

### `gpd_variance_u`

The group `RM-GPD-VARIANCE-U` of the copybook `rmuncert` holds the values and the answer. The call is `rm_extreme_gpd_variance_propagate`.

**In plain words:** Same as [gpd_variance](#gpd_variance), but each input comes with its `std_dev` and the answer also tells you how sure it is.

## Functions that COBOL does not offer

Some measured forms are not in the copybook `rmuncert`. They are missing because the copybook has
no group for them: a result with several parts (`l_moments`, `gradient`), or a function that has
only a plain call (`return_period`, `l_kurtosis`). Use the plain call for these functions.

Not in this language: gev_l_kurtosis_propagate gev_l_kurtosis_u gev_l_moments_propagate gev_l_moments_u gev_return_period_propagate gev_return_period_u gpd_l_kurtosis_propagate gpd_l_kurtosis_u gpd_l_moments_propagate gpd_l_moments_u gev_return_level_gradient_propagate gev_return_level_gradient_u gpd_return_level_gradient_propagate gpd_return_level_gradient_u gpd_return_period_propagate gpd_return_period_u

<!-- extra-calls:begin -->
## Additional plain calls

Copy `rmextra` in working-storage for the result storage used below, and `rmdetail`
for the error detail. Declare real inputs as `COMP-2` and counts (`data-count`,
`r`, `k`, `run-length`) as `BINARY-DOUBLE UNSIGNED`. Declare `rc` as `BINARY-LONG`.
`data-items` is a table of `COMP-2`, passed from its first element. Its count is
the number of elements, not bytes. `covariance` is a nine-element `COMP-2` table,
row by row in loc, scale, shape order for GEV and rate, scale, shape order for GPD.
The GPD rate is the exceedance probability per observation; threshold is fixed.
`z` is the positive normal multiplier for a delta-method interval; `critical`
is the positive likelihood-ratio cutoff for a shape profile interval.

Check `rc` before reading results. All calls below share the C validation and error
detail rules. The output storage is reused by the next call. Array results occupy
consecutive `RM-EXTRA-VALUE` elements starting at 1. `runs_cluster_count` writes
`RM-EXTRA-COUNT` instead. `version` returns a pointer and has no status or detail.

The existing `cobol/test/replay.cob` and generated dispatcher replay all numerical
calls against the native reference results from `tests/data/`, including invalid inputs.
`cobol/test/version.cob` checks the version string separately.

### `gev_l_kurtosis`

```cobol
CALL "rm_extreme_gev_l_kurtosis" USING
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The dimensionless GEV L-kurtosis.

### `gev_observed_information`

```cobol
CALL "rm_extreme_gev_observed_information" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE loc
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Nine observed-information entries, row by row in loc, scale, shape order.

### `gev_r_largest_log_likelihood`

```cobol
CALL "rm_extreme_gev_r_largest_log_likelihood" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE r
    BY VALUE loc
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The GEV log-likelihood for blocks of r largest observations.

Store each block consecutively, with its r values in descending order.

### `gev_return_level_gradient`

```cobol
CALL "rm_extreme_gev_return_level_gradient" USING
    BY VALUE period
    BY VALUE loc
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE RM-EXTRA-VALUE(2)
    BY REFERENCE RM-EXTRA-VALUE(3)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Three derivatives of the return level, in loc, scale, shape order.

### `gev_return_level_interval`

```cobol
CALL "rm_extreme_gev_return_level_interval" USING
    BY VALUE period
    BY VALUE loc
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE covariance
    BY VALUE z
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Two return-level bounds, lower then upper, in data units.

### `gev_return_level_variance`

```cobol
CALL "rm_extreme_gev_return_level_variance" USING
    BY VALUE period
    BY VALUE loc
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE covariance
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The return-level variance in squared data units.

### `gev_return_period`

```cobol
CALL "rm_extreme_gev_return_period" USING
    BY VALUE level
    BY VALUE loc
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The return period of a level, in blocks.

### `gev_score`

```cobol
CALL "rm_extreme_gev_score" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE loc
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Three log-likelihood derivatives, in loc, scale, shape order.

### `gpd_l_kurtosis`

```cobol
CALL "rm_extreme_gpd_l_kurtosis" USING
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The dimensionless GPD L-kurtosis.

### `gpd_observed_information`

```cobol
CALL "rm_extreme_gpd_observed_information" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE threshold
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Four observed-information entries, row by row in scale, shape order.

### `gpd_profile_log_likelihood`

```cobol
CALL "rm_extreme_gpd_profile_log_likelihood" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE threshold
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Two results: the maximizing scale, then the profile log-likelihood at a fixed shape.

### `gpd_return_level_gradient`

```cobol
CALL "rm_extreme_gpd_return_level_gradient" USING
    BY VALUE period
    BY VALUE rate
    BY VALUE threshold
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE RM-EXTRA-VALUE(2)
    BY REFERENCE RM-EXTRA-VALUE(3)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Three derivatives of the return level, in rate, scale, shape order.

### `gpd_return_level_interval`

```cobol
CALL "rm_extreme_gpd_return_level_interval" USING
    BY VALUE period
    BY VALUE rate
    BY VALUE threshold
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE covariance
    BY VALUE z
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Two return-level bounds, lower then upper, in data units.

### `gpd_return_level_variance`

```cobol
CALL "rm_extreme_gpd_return_level_variance" USING
    BY VALUE period
    BY VALUE rate
    BY VALUE threshold
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE covariance
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The return-level variance in squared data units.

### `gpd_return_period`

```cobol
CALL "rm_extreme_gpd_return_period" USING
    BY VALUE level
    BY VALUE rate
    BY VALUE threshold
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The return period of a level, in observations.

### `gpd_score`

```cobol
CALL "rm_extreme_gpd_score" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE threshold
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Two log-likelihood derivatives, in scale, shape order; the threshold is fixed.

### `gpd_shape_profile_interval`

```cobol
CALL "rm_extreme_gpd_shape_profile_interval" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE threshold
    BY VALUE critical
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** Two shape bounds, lower then upper, from the profile likelihood.

### `hill_estimator`

```cobol
CALL "rm_extreme_hill_estimator" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE k
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The Hill tail-shape estimate from the largest k observations.

Pass positive data sorted in ascending order. `k` selects upper order statistics;
the library checks the sample size and estimator domain.

### `intervals_extremal_index`

```cobol
CALL "rm_extreme_intervals_extremal_index" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE threshold
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The extremal index estimated from intervals between threshold exceedances.

### `moment_estimator`

```cobol
CALL "rm_extreme_moment_estimator" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE k
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The moment tail-shape estimate from the largest k observations.

Pass positive data sorted in ascending order. `k` selects upper order statistics;
the library checks the sample size and estimator domain.

### `pickands_estimator`

```cobol
CALL "rm_extreme_pickands_estimator" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE k
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The Pickands tail-shape estimate using the k, 2k and 4k upper order statistics.

Pass data sorted in ascending order, with `k >= 1` and at least `4k` observations.
The data need not be positive; the selected spacings must be positive.

### `point_process_log_likelihood`

```cobol
CALL "rm_extreme_point_process_log_likelihood" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE threshold
    BY VALUE blocks
    BY VALUE loc
    BY VALUE scale
    BY VALUE shape
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The point-process log-likelihood of threshold exceedances over blocks.

### `runs_cluster_count`

```cobol
CALL "rm_extreme_runs_cluster_count" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE threshold
    BY VALUE run-length
    BY REFERENCE RM-EXTRA-COUNT
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The number of exceedance clusters separated by run observations at or below the threshold.

### `runs_extremal_index`

```cobol
CALL "rm_extreme_runs_extremal_index" USING
    BY REFERENCE data-items
    BY VALUE data-count
    BY VALUE threshold
    BY VALUE run-length
    BY REFERENCE RM-EXTRA-VALUE(1)
    BY REFERENCE rm-extreme-error-detail RETURNING rc
END-CALL
```

**In plain words:** The extremal index estimated as clusters divided by exceedances.

### `version`

```cobol
CALL "rm_extreme_version" RETURNING RM-EXTRA-VERSION END-CALL
```

**In plain words:** Returns the library version as immutable text ending in a NUL byte.
Declare a `PIC X(64)` item in linkage, set its address to `RM-EXTRA-VERSION`,
then `UNSTRING` it with `DELIMITED BY LOW-VALUE`. Do not change or free the text.
<!-- extra-calls:end -->

## Release notes

### Next

- A user page for COBOL, and tests of the COBOL examples.
- Measured forms (`-U` groups of the copybook `rmuncert`) for 17 functions.

### 0.1.1

- First COBOL copybooks, for the plain calls of the C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-extreme/blob/main/LICENSE-APACHE), at your option.
<!-- user-page -->
