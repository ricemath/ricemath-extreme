# Worked examples

These examples show how extreme value functions answer common planning questions.

## Estimate a 100-year river level

Yearly river maxima have a GEV location of 10 metres, scale of 2 metres, and shape of 0.1. Find the level that has a 1 in 100 chance of being exceeded in one year.

```rust
use ricemath_extreme::gev_return_level;
let level = gev_return_level(100.0_f64, 10.0, 2.0, 0.1)?;
println!("100-year river level: {level:.4} m");
```

```python
import pyrmathextreme as rx

level = rx.gev_return_level(period=100, loc=10, scale=2, shape=0.1)
print(f"100-year river level: {level:.4f} m")
```

```text
100-year river level: 21.6820 m
```

This level helps set a target height for flood protection.

## Plan for heavy rainfall above a threshold

Rainfall above a 10 millimetre threshold follows a GPD with scale 2 millimetres and shape 0.1. Estimate the mean amount above a 14 millimetre level.

```rust
use ricemath_extreme::gpd_mean_excess;
let excess = gpd_mean_excess(14.0_f64, 10.0, 2.0, 0.1)?;
println!("mean excess above 14 mm: {excess:.4} mm");
```

```python
import pyrmathextreme as rx

excess = rx.gpd_mean_excess(level=14, threshold=10, scale=2, shape=0.1)
print(f"mean excess above 14 mm: {excess:.4f} mm")
```

```text
mean excess above 14 mm: 2.4444 mm
```

This estimate describes the average added rainfall after the 14 millimetre level is passed.

## Check a rainfall threshold against observations

Eight rainfall measurements are in millimetres. Find their average excess above a 12 millimetre threshold.

```rust
use ricemath_extreme::mean_excess;
let data = [12.2_f64, 10.4, 16.0, 11.5, 13.1, 14.3, 19.2, 10.9];
let excess = mean_excess(&data, 12.0)?;
println!("observed mean excess: {excess:.4} mm");
```

```python
import pyrmathextreme as rx

data = [12.2, 10.4, 16.0, 11.5, 13.1, 14.3, 19.2, 10.9]
excess = rx.mean_excess(data, threshold=12)
print(f"observed mean excess: {excess:.4f} mm")
```

```text
observed mean excess: 2.9600 mm
```

This observed average helps assess whether 12 millimetres is a useful threshold.
