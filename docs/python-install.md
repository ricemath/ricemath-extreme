# Install pyrmathextreme

## Requirements

You need Python 3.11 or later (`requires-python = ">=3.11"`).
Each wheel has the tag `cp311-abi3`.
Thus one wheel for each platform serves Python 3.11 and later.
The package has no runtime dependency.
The [wheel notes](python-wheels.md) list the platforms.

## Install in a virtual environment

On Linux and macOS, run:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathextreme
```

On Windows, run these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathextreme
```

## Check the installation

Run this command:

```sh
python -c "import pyrmathextreme as rx; print(rx.gev_return_level(100, 10, 2, 0.1))"
```

The command prints a number that is approximately `21.681952`.
You can also run this check in Python:

```python
import pyrmathextreme as rx

level = rx.gev_return_level(period=100, loc=10, scale=2, shape=0.1)
print(f"{level:.6f}")
print(rx.BACKEND)
```

## Build from source

Use these steps when no wheel matches your platform.
The wheel workflow builds no source distribution.
Thus start from a copy of the [repository](https://github.com/ricemath/ricemath-extreme).

1. Install Rust. The file `rust-toolchain.toml` selects the `stable` channel.
2. Use Rust 1.85 or later, because the pyo3 crate declares this minimum version.
3. Install maturin.
4. Build the C library.
5. Copy the C library into the package.
6. Build the wheel with the command that `tools/gate.sh` uses.
7. Install the wheel.

On Linux, run these commands from the repository root:

```sh
python3 -m pip install "maturin>=1.0,<2.0"
cargo build --release --locked -p ricemath-extreme-capi
mkdir -p python/pyrmathextreme/_lib
cp target/release/libricemath_extreme_capi.so python/pyrmathextreme/_lib/
python3 -m pip wheel -q --no-deps --no-build-isolation --no-index -w target/wheels ./python
python3 -m pip install target/wheels/pyrmathextreme-*.whl
```

On macOS, copy `libricemath_extreme_capi.dylib`.
On Windows, copy `ricemath_extreme_capi.dll`.

## Use a C library that you built

The package loads the C library at import time.
It searches in this order:

1. The file that the environment variable `RICEMATH_EXTREME_LIB` names.
2. The directory `_lib/` in the package.
3. The directory `target/release/` of a repository copy.

On Linux, for example:

```sh
export RICEMATH_EXTREME_LIB="$PWD/target/release/libricemath_extreme_capi.so"
```

This variable selects the C library for the `ctypes` layer.
It does not change the calculations of the compiled pyo3 module.

## Error when no library is found

The import raises `LibraryNotFoundError`, which is an `OSError`.
The message has this form:

```text
no C library: set RICEMATH_EXTREME_LIB to a file, install the pyrmathextreme wheel (<wheel file>), or build <build file>
```

If `RICEMATH_EXTREME_LIB` names a file that does not exist, the message starts with `no C library at`.
In this case, correct the variable or remove it.

## Uninstall

```sh
pip uninstall pyrmathextreme
```
