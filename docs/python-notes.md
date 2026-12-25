# pyrmathextreme: notes for Python users

## Number types

Give numbers as `float` or `int`.
Results are Python `float` values, but `runs_cluster_count` returns an `int`.
The package applies `int()` to the counts `r`, `run` and `k`, so it cuts off a fraction.

## The f32 forms

Each numerical function has a second form with the suffix `_f32`.
It rounds the inputs to f32, calculates in f32 and returns Python `float` values.

```python
import pyrmathextreme as rx

print(rx.gev_cdf(1, 0, 1, 0.1))
print(rx.gev_cdf_f32(1, 0, 1, 0.1))
```

## Sequences and buffers

Give data as a sequence of numbers, such as a `list`, a `tuple` or an `array.array`.
The package copies the data for each call.
The pyo3 module reads a buffer directly when its item type matches the precision.
Vector results are tuples, and matrix results are tuples of row tuples.

```python
from array import array

import pyrmathextreme as rx

data = [1.0, 2.0, 3.0, 4.0, 5.0, 7.0, 9.0]
print(rx.sample_l_moments(data))
print(rx.sample_l_moments(tuple(data)))
print(rx.sample_l_moments(array("d", data)))
print(rx.sample_l_moments(memoryview(array("d", data))))
```

## Order of the data

PWM fits, sample L-moments and tail estimators need data in ascending order.
The runs and intervals estimators need data in time order.

## NaN and infinity

Every numeric input must be finite.
NaN or infinity raises `InvalidInputError`.

```python
import math

import pyrmathextreme as rx

for bad in (math.nan, math.inf):
    try:
        rx.gev_cdf(bad, 0, 1, 0.1)
    except rx.InvalidInputError as error:
        print(error.name, error.reason)
```

## Exceptions

A Rust error gets a C status code, and the code selects the exception class.
All these classes are subclasses of `ExtremeError`.

| Exception | Also a | C status kind | Rust error |
| --- | --- | ---: | --- |
| `InvalidInputError` | `ValueError` | 1 | `InvalidInput` |
| `NoValueError` | `ArithmeticError` | 2 | `NoValue` |
| `NoConvergenceError` | `ArithmeticError` | 3 | `NoConvergence` |
| `NullPointerError` | `ValueError` | 4 | none |
| `PanicError` | `RuntimeError` | 5 | none |
| `UnknownError` | `RuntimeError` | 6 or other | none |

The attribute `status` is the full C code, and `kind` is its low byte.
The attributes `name` and `reason` describe the input and the problem.
Incorrect argument types or shapes can raise `TypeError` or `ValueError`.
Catch the classes from `pyrmathextreme`, not from its private modules.

```python
import pyrmathextreme as rx

try:
    rx.gev_cdf(0, loc=0, scale=-1, shape=0.1)
except rx.InvalidInputError as error:
    print(error.kind, error.name, error.position)
```

## Keyword arguments and defaults

You can give each function argument by position or by name.
No function argument has a default value.
A covariance `cov` is a 3 by 3 sequence of rows.

```python
import pyrmathextreme as rx

cov = [[0.1, 0.0, 0.0], [0.0, 0.2, 0.0], [0.0, 0.0, 0.01]]
print(rx.gev_return_level_interval(period=100, loc=10, scale=2, shape=0.1, cov=cov, z=1.96))
```

## Threads and the GIL

The pyo3 module converts the inputs and then releases the GIL for the calculation.
The `ctypes` layer also releases the GIL during the C call.
Thus calls in different threads can run at the same time.
Do not change a data sequence while a call copies it.

## The pyo3 module or the ctypes layer

The package uses the compiled pyo3 module when it can import it.
If not, it uses the `ctypes` layer with the C library.
Both have the same public names and signatures.
The import needs the C library in both cases, and `__version__` is the version of that library.

```python
import pyrmathextreme as rx

print(rx.BACKEND)  # "pyo3" or "ctypes"
print(rx.__version__)
```

## Source package and free-threaded Python

The source package is built with `maturin sdist` and holds no C library: the pyo3 module file exports the C functions (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), and the ctypes layer loads that file as its last place.
The free-threaded build uses the Cargo feature `free-threaded` without the `abi3` feature, because the stable ABI does not serve free-threaded Python, and the module then declares `gil_used = false`.
`.github/workflows/wheels.yml` builds both as the artifacts `extra-sdist` and `extra-freethreaded-*`, and the job `publish` takes only `wheels-*`.

## Differences from the Rust API

Python has all functions in one namespace, so `gev::gev_cdf` in Rust is `rx.gev_cdf`.
A Rust function returns a `Result`, but a Python function returns the value or raises an exception.
The generic Rust precision becomes two names, with and without `_f32`.
Fits return a frozen `Params` dataclass with `loc`, `scale` and `shape`.
L-moment functions return a frozen `LMoments` dataclass with `l1`, `l2`, `l3` and `t3`.

## GPD fits and the threshold

A GPD fit keeps your threshold as `loc` in the result.

## Units and shape

Data, levels, locations, scales and thresholds have the unit of your data.
GEV periods count blocks, and GPD periods count observations.
A positive shape gives a heavy upper tail.
scipy `genextreme` uses `c = -shape`, and `genpareto` uses `c = shape`.
The [Python document](python.md) gives all arguments and results.
