# Use numbers with an uncertainty

Every measured number has an error. This page shows how to give the error with each input and get the error of the result. Read it after you can use the plain functions. You can use the whole library without it.

## When to use it

Use it when you know how sure each input is, for example the standard error of a fitted `loc`, `scale` or `shape`. You then get the result and its `std_dev`: one number that says how much the result can change because of the inputs.

`std_dev` is a standard deviation, not a variance. It has the unit of its input. For a temperature it is a difference. A `std_dev` of 0 is an exact input. A `std_dev` that is negative, infinite or not a number gives an error that names `std_dev`.

## Without uncertainty nothing changes

The plain call keeps its signature, its types, its error messages and its result bits. It is not slower. It needs no new argument and nothing more to install. The uncertain call is a second function: in Rust and Go the name has the suffix `_u` or `U`, and in Java the name stays the same.

The value of an uncertain result has the same bits as the plain result.

## The same call, plain and uncertain

The change is small: give one measured number (value, `std_dev`) for each input, in the order of the plain function.

**Plain (Rust)**

```rust
use ricemath_extreme::gev_return_level;
let level = gev_return_level(100.0_f64, 10.0, 2.0, 0.1)?;
println!("100-block return level: {level:.4}");
```

```text
100-block return level: 21.6820
```

**Uncertain (Rust)**

```rust
use ricemath_extreme::gev_return_level_u;
use ricemath_extreme::uncertain::Measured;
let m = |v: f64, sd: f64| Measured::new(v, sd).unwrap();
// period exact; loc 10 +/- 0.5; scale 2 +/- 0.1; shape 0.1 +/- 0.02
let r = gev_return_level_u(m(100.0, 0.0), m(10.0, 0.5), m(2.0, 0.1), m(0.1, 0.02))?;
println!("level: {:.4} +/- {:.4}", r.value, r.std_dev);
```

```text
level: 21.6820 +/- 0.9622
```

**Plain (Go)**

```go
plain, _ := GevReturnLevel(100.0, 10.0, 2.0, 0.1)
fmt.Printf("%.4f\n", plain)
```

**Uncertain (Go)**

```go
r, _ := GevReturnLevelU(Exact(100), Measured{10, 0.5}, Measured{2, 0.1}, Measured{0.1, 0.02})
fmt.Printf("level: %.4f +/- %.4f\n", r.Value, r.StdDev)
```

```text
21.6820
level: 21.6820 +/- 0.9622
```

**C#:** the method name stays the same. Give `Measured` inputs (`Measured.Exact(x)` for an exact one) and read `Value` and `StdDev` of the result. See the [C# page](../../csharp/README.md).

```csharp
var level = Extreme.GevReturnLevel(Measured.Exact(100), new Measured(10, 0.5), new Measured(2, 0.2), new Measured(0.1, 0.05));
Console.WriteLine("uncertain return level: " + level);
```

```text
uncertain return level: 21.681952475926458 +/- 1.9250745482643004
```

**Java:** the method name stays the same. Give `Measured` inputs and read `value()` and `stdDev()` of the result. See the [Java page](../../java/README.md).

## How the result is calculated

The method is first order. The variance of the result is the sum over `i` and `j` of `g[i] g[j] u[i] u[j] r[i][j]`. Here `g` are the partial derivatives, `u` the standard deviations and `r` the correlation matrix. It is good when the inputs are small compared with the scale on which the function bends. For a large `std_dev` the real spread can differ.

## Warnings

A `near_limit` warning means that the nominal value plus or minus 2 `std_dev` of an input leaves its range, or that a corner of the formula is near. You get the full result and a warning that names the input. It is not a failure. A nominal value outside the range is an error, as in the plain call.

Here `scale` is 0.15 with `std_dev` 0.1, so 2 `std_dev` reach below 0:

```text
level: 10.8761 +/- 0.7701
warning: near_limit: scale
```

Near a corner, the formula changes but the output does not jump. You get the larger `std_dev` of the sides that meet there.

## An output that is unavailable

Near a jump, the output value changes by more than a small part of its `std_dev`. Then no `std_dev` would be right, so that output is unavailable, with the reason. The other outputs of the call are normal. A function with one output, or with no output left, gives an error. Use another nominal point, or use the plain call, which has no `std_dev`.

## Correlated inputs

By default the inputs are independent. If they are linked, for example `loc` and `scale` from one fit, give a correlation matrix (symmetric, ones on the diagonal). In Rust use the `_propagate` form, which takes arrays of values and standard deviations, the matrix, and returns the gradient too. A correlation can raise or lower the `std_dev`.

For JavaScript, Perl and MATLAB, the inputs count as independent.

## Which functions

See [the function reference](../pages/functions.md): each function says if it has an uncertain form, when it warns and when an output is unavailable.

## One type for all ricemath libraries

The `Measured` type is shared by the ricemath libraries: it is the type `Measured` of the crate `ricemath-core` (`num_core::measured`), so a measured value of one library goes into a `_u` function of another.
