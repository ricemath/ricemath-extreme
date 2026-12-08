# pyrmathextreme wheels

## Platforms

The workflow `.github/workflows/wheels.yml` builds these wheels with maturin:

| Operating system | CPU | Wheel platform tag | Python and ABI tag | Build runner |
| --- | --- | --- | --- | --- |
| Linux (glibc) | x86_64 | `manylinux*_x86_64` | `cp311-abi3` | `ubuntu-24.04` |
| Linux (glibc) | aarch64 | `manylinux*_aarch64` | `cp311-abi3` | `ubuntu-24.04-arm` |
| macOS | x86_64 | `macosx_*_x86_64` | `cp311-abi3` | `macos-15-intel` |
| macOS | arm64 | `macosx_*_arm64` | `cp311-abi3` | `macos-15` |
| Windows | x64 | `win_amd64` | `cp311-abi3` | `windows-2022` |

The `*` in a tag stands for a version number.
The workflow builds no musllinux wheel.
It sets `manylinux: auto` and does not set a minimum glibc version.
It does not set a minimum macOS version.

## Contents of a wheel

- The compiled pyo3 module `pyrmathextreme/_native_pyo3`.
- The C library in `pyrmathextreme/_lib/`.
- The `ctypes` layer and the other Python files of the package.
- The marker file `py.typed`.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`.

## Runtime dependencies

A wheel has no runtime dependency.
The package uses only the Python standard library.

## Source distribution

The workflow builds wheels only.
It builds no source distribution.
To build from source, read the [install guide](python-install.md#build-from-source).

## How the workflow runs

The workflow starts when a tag that starts with `v` is pushed.
You can also start it manually.
Each job installs its wheel.
Then it runs the replay test and the import test with the pyo3 module.
Each job stores its wheel as a workflow artifact.
The workflow has no step that uploads to PyPI.
