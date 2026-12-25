# Go package `extreme`

A pure Go port of every function of the Rust crate. The package is `extreme` in the directory `go/`.

## Status

| Part | Content | State |
|---|---|---|
| 1 | Package base, errors, types, special functions | done |
| 2 | GEV and GPD distributions | done |
| 3 | Moments and L-moments | done |
| 4 | Likelihoods, scores, information | done |
| 5 | PWM fits and return levels | done |
| 6 | GPD maximum likelihood and profile functions | done |
| 7 | GEV maximum likelihood and threshold functions | done |
| 8 | This document, the checked example, the README line | done |
| 9 | cgo package | done |

## Use

Module path: `ricemath.com/extreme`. Package name: `extreme`.
Go 1.24 or newer. The package uses the standard library only.

Install from the module proxy:

```sh
go get ricemath.com/extreme@latest
```

See [go/README.md](../go/README.md).

## API

Each function is generic over the type set `Float` (`~float32 | ~float64`).
A call with `float32` arguments gives a `float32` result; a call with `float64` arguments gives a `float64` result.
The units are the units of the Rust crate: `x`, `loc`, `scale`, `threshold`, `level` and sample values are in the data unit;
`shape`, probabilities, `rate` and `period` have no unit. Log densities depend on the data unit.
A Rust function `snake_name` is the Go function in the same row, in `CamelCase`.

| Rust | Go |
|---|---|
| `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile` | `GevPdf`, `GevLnPdf`, `GevCdf`, `GevSf`, `GevQuantile` |
| `gev_fit_mle` | `GevFitMle` |
| `gpd_pdf`, `gpd_ln_pdf`, `gpd_cdf`, `gpd_sf`, `gpd_quantile` | `GpdPdf`, `GpdLnPdf`, `GpdCdf`, `GpdSf`, `GpdQuantile` |
| `gpd_fit_mle`, `gpd_profile_log_likelihood`, `gpd_shape_profile_interval` | `GpdFitMle`, `GpdProfileLogLikelihood`, `GpdShapeProfileInterval` |
| `gev_log_likelihood`, `gpd_log_likelihood`, `gev_r_largest_log_likelihood`, `point_process_log_likelihood` | `GevLogLikelihood`, `GpdLogLikelihood`, `GevRLargestLogLikelihood`, `PointProcessLogLikelihood` |
| `gev_score`, `gev_observed_information`, `gpd_score`, `gpd_observed_information` | `GevScore`, `GevObservedInformation`, `GpdScore`, `GpdObservedInformation` |
| `gev_l_moments`, `gpd_l_moments`, `gev_l_kurtosis`, `gpd_l_kurtosis` | `GevLMoments`, `GpdLMoments`, `GevLKurtosis`, `GpdLKurtosis` |
| `gev_mean`, `gev_variance`, `gpd_mean`, `gpd_variance` | `GevMean`, `GevVariance`, `GpdMean`, `GpdVariance` |
| `gev_fit_pwm`, `gpd_fit_pwm` | `GevFitPwm`, `GpdFitPwm` |
| `gev_return_level`, `gpd_return_level` | `GevReturnLevel`, `GpdReturnLevel` |
| `gev_return_level_gradient`, `gpd_return_level_gradient` | `GevReturnLevelGradient`, `GpdReturnLevelGradient` |
| `gev_return_level_variance`, `gpd_return_level_variance` | `GevReturnLevelVariance`, `GpdReturnLevelVariance` |
| `gev_return_period`, `gpd_return_period` | `GevReturnPeriod`, `GpdReturnPeriod` |
| `gev_return_level_interval`, `gpd_return_level_interval` | `GevReturnLevelInterval`, `GpdReturnLevelInterval` |
| `sample_l_moments` | `SampleLMoments` |
| `runs_cluster_count`, `runs_extremal_index`, `intervals_extremal_index` | `RunsClusterCount`, `RunsExtremalIndex`, `IntervalsExtremalIndex` |
| `mean_excess`, `gpd_mean_excess` | `MeanExcess`, `GpdMeanExcess` |
| `hill_estimator`, `moment_estimator`, `pickands_estimator` | `HillEstimator`, `MomentEstimator`, `PickandsEstimator` |
| `Params` | `Params[T]` (fields `Loc`, `Scale`, `Shape`) |
| `LMoments` | `LMoments[T]` (fields `L1`, `L2`, `L3`, `T3`) |
| `Error::InvalidInput` | `InvalidInputError`, sentinel `ErrInvalidInput` |
| `Error::NoValue` | `NoValueError`, sentinel `ErrNoValue` |
| `Error::NoConvergence` | `NoConvergenceError`, sentinel `ErrNoConvergence` |

Every function returns `(result, error)`. A gradient is `[3]T` or `[2]T`, an information matrix is `[3][3]T` or `[2][2]T`.

## Errors

The package has 3 sentinels: `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`.
The functions return the pointer types `*InvalidInputError`, `*NoValueError` and `*NoConvergenceError`.
Use `errors.Is(err, extreme.ErrNoValue)` to test the category, also through a wrapped error.
Use `errors.As` to read the fields: `Name` and `Reason` of `InvalidInputError`, `Reason` of the other two.

The texts are the texts of the Rust `Display`:

| Type | Text |
|---|---|
| `InvalidInputError` | `invalid input <Name>: <Reason>` |
| `NoValueError` | `no value: <Reason>` |
| `NoConvergenceError` | `no convergence: <Reason>` |

## Results and bits

The Go functions take the steps of the Rust code. A Go result is not bit-identical to the Rust result:
the transcendental functions of Go's `math` are not the libm algorithms, and Go computes the `float32` ones in `float64`.
So a Go result can differ from the Rust result in the last bits.
The Go tests hold every result within the tolerance of each fixture row, the same bounds as the Rust tests.

A product that feeds a sum is written `T(x*y) + z`. The conversion makes the rounding explicit, so no architecture fuses the product into an FMA.

## Tests

The Go tests replay the fixture files of `tests/fixtures/`. The Go steps of `tools/gate.sh` are:

- `gofumpt` and `goimports` (format check)
- `go vet`
- `staticcheck`
- `golangci-lint` with `go/.golangci.yml`
- `go test -race`
- cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x

Run the tests of the examples and of this document with `cd go && go test -race -run 'Example|Docs' -v ./...`.

## Example

The code below is kept equal to `go/example_test.go` by `TestDocsGoHoldsTheExample`.

```go
density, err := extreme.GevPdf(-3.0, 0.0, 1.0, -2.0)
if err != nil {
	panic(err)
}
fmt.Printf("gev_pdf = %.10g\n", density)
```

```go
_, err := extreme.GevLnPdf(0.5, 0.0, 1.0, -2.0)
var noValue *extreme.NoValueError
fmt.Println(errors.Is(err, extreme.ErrNoValue), errors.Is(err, extreme.ErrInvalidInput))
if errors.As(err, &noValue) {
	fmt.Println(noValue.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
gev_pdf = 0.02681734537
true false
x is outside the support: the density is 0
```

## cgo package

The optional package `ricemath.com/extreme/cgo` (package `extremecgo`) calls the Rust code itself through the C library of `capi/`. A Go user who needs the exact Rust results can use it; the pure Go package `extreme` stays the default.

Build the static library first, then use the package with cgo and a C compiler:

```sh
cargo build --release -p ricemath-extreme-capi
cd go && go test ./cgo/
```

It has the functions of package `extreme` for `float64` with the same names and signatures, and the `float32` forms with the suffix `F32`, for each Rust function that the C header declares. The Rust functions without a C function are listed in the package comment; they exist only in package `extreme`. Errors have the types of package `extreme`. With `CGO_ENABLED=0` only the package comment is built.

A test compares both packages on every row of `tests/fixtures/values.tsv` and `values_f32.tsv`: both give a value or both give the same error kind, both are within `k * eps * scale` of the oracle, and they differ by at most `2 * k * eps * scale`.

Benchmarks of one run (`go test -run '^$' -bench . ./cgo/`; the arguments are those of the first good row of each function; the calls go through `reflect`, which adds a fixed cost to every row). CPU: Intel Xeon E5-2650 v4.

| Benchmark | ns/op |
| --- | --- |
| `BenchmarkGevFitMleGo` | 149116 |
| `BenchmarkGevFitMleCgo` | 80459 |
| `BenchmarkGevPdfGo` | 1718 |
| `BenchmarkGevPdfCgo` | 1725 |

Which package to choose: use `extreme` by default (no C toolchain, cross builds, no call cost). Use `extremecgo` when you need the exact Rust results, or for a long fit such as `GevFitMle`, where the Rust code is faster. For a short call such as a pdf, the two cost the same.

## Uncertainty

The plain functions above do not change: their signatures and results are the same.
A `U` function takes a `Measured` (a value and a standard deviation) for each input and returns a `Result` with the value, the standard deviation and the gradient.
The value of a `U` call is the value of the plain call. The code below is kept equal to `go/uncertain_example_test.go`.

Plain call:

```go
pdf, err := extreme.GevPdf(1.2, 0.5, 1.5, -0.7)
if err != nil {
	panic(err)
}
fmt.Printf("plain: %.6g\n", pdf)
```

The same call with `GevPdfU`:

```go
r, err := extreme.GevPdfU(
	extreme.Measured{Value: 1.2, StdDev: 0.01},
	extreme.Measured{Value: 0.5, StdDev: 0.01},
	extreme.Measured{Value: 1.5, StdDev: 0.01},
	extreme.Measured{Value: -0.7, StdDev: 0.01},
)
if err != nil {
	panic(err)
}
fmt.Printf("uncertain: %.6g, std_dev > 0: %v\n", r.Value, r.StdDev > 0)
```

Every function that has an uncertainty form in the C header has a `U` function and a `Propagate` function in Go: `GevPdf`, `GevLnPdf`, `GevCdf`, `GevSf`, `GevQuantile`, `GevMean`, `GevVariance`, `GevLKurtosis`, `GevLMoments`, `GevReturnLevel`, `GevReturnPeriod`, `GevReturnLevelGradient`, and the same for `Gpd` (with `GpdMeanExcess` in addition). A coverage test in the gate (`tests/go_uncertainty_coverage.rs`) fails when one is missing.

A second example, plain call and `GpdMeanU`:

```go
mean, err := extreme.GpdMean(0.5, 1.5, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("plain: %.6g\n", mean)
r, err := extreme.GpdMeanU(
	extreme.Measured{Value: 0.5, StdDev: 0.01},
	extreme.Measured{Value: 1.5, StdDev: 0.01},
	extreme.Measured{Value: 0.2, StdDev: 0.01},
)
if err != nil {
	panic(err)
}
fmt.Printf("uncertain: %.6g, std_dev > 0: %v\n", r.Value, r.StdDev > 0)
```

The tests replay `tests/data/uncertain_reference.tsv` for the ten distribution functions: value, standard deviation and gradient.
