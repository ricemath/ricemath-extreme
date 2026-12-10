# extreme

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/extreme.svg)](https://pkg.go.dev/ricemath.com/extreme)

The package `extreme` calculates extreme value statistics for float32 and float64: the GEV and GPD distributions, maximum likelihood and PWM fits, L-moments, return levels and threshold diagnostics. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/extreme@latest
```

The package needs Go 1.24 or later (the `go` line of `go.mod`). It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	extreme "ricemath.com/extreme"
)

func main() {
	density, err := extreme.GevPdf(-3.0, 0.0, 1.0, -2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("gev_pdf = %.10g\n", density)
}
```

```text
gev_pdf = 0.02681734537
```

## Functions

| Name | Use |
|---|---|
| `GevPdf`, `GevLnPdf`, `GevCdf`, `GevSf`, `GevQuantile` | GEV density, log density, distribution, survival and quantile |
| `GpdPdf`, `GpdLnPdf`, `GpdCdf`, `GpdSf`, `GpdQuantile` | GPD density, log density, distribution, survival and quantile |
| `GevFitMle`, `GpdFitMle` | maximum likelihood fits |
| `GevFitPwm`, `GpdFitPwm` | probability weighted moment fits |
| `GpdProfileLogLikelihood`, `GpdShapeProfileInterval` | GPD profile likelihood and shape interval |
| `GevLogLikelihood`, `GpdLogLikelihood`, `GevRLargestLogLikelihood`, `PointProcessLogLikelihood` | log likelihoods |
| `GevScore`, `GevObservedInformation`, `GpdScore`, `GpdObservedInformation` | scores and observed information |
| `GevLMoments`, `GpdLMoments`, `GevLKurtosis`, `GpdLKurtosis`, `SampleLMoments` | L-moments |
| `GevMean`, `GevVariance`, `GpdMean`, `GpdVariance` | mean and variance |
| `GevReturnLevel`, `GpdReturnLevel`, `GevReturnPeriod`, `GpdReturnPeriod` | return levels and periods |
| `GevReturnLevelGradient`, `GpdReturnLevelGradient`, `GevReturnLevelVariance`, `GpdReturnLevelVariance`, `GevReturnLevelInterval`, `GpdReturnLevelInterval` | return level gradient, variance and interval |
| `RunsClusterCount`, `RunsExtremalIndex`, `IntervalsExtremalIndex` | declustering and extremal index |
| `MeanExcess`, `GpdMeanExcess`, `HillEstimator`, `MomentEstimator`, `PickandsEstimator` | threshold diagnostics and tail index estimators |
| `Params[T]`, `LMoments[T]` | result types |

## Errors

Each function returns `(result, error)`. The package has 3 sentinels: `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`. Use `errors.Is` to test the category. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the fields. The texts are the texts of the Rust `Display`.

## Accuracy

A Go result is not bit-identical to the Rust result. The transcendental functions of Go's `math` are not the libm algorithms, and Go computes the `float32` ones in `float64`. The Go tests hold every result within the tolerance of each fixture row, the same bounds as the Rust tests.

## Versions

A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/extreme
- https://github.com/ricemath/ricemath-extreme/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
