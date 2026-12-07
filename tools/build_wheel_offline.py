"""Build the pyrmextreme abi3 wheel without maturin, for a gate machine that has no maturin.

The wheel has the same layout as the maturin build of python/pyproject.toml ([tool.maturin]):
the pyo3 module pyrmextreme/_native_pyo3.abi3.so and the ctypes layer (the Python files of
pyrmextreme/ and the C library in pyrmextreme/_lib/). The release and CI builds use maturin
(.github/workflows/wheels.yml); tools/gate.sh uses this script only when maturin is missing.

Usage: python3 -I tools/build_wheel_offline.py <repo root> <output folder>
"""

from __future__ import annotations

import base64
import hashlib
import os
import subprocess
import sys
import sysconfig
import tomllib
import zipfile
from pathlib import Path

PACKAGE = "pyrmextreme"
MODULE_FILE = "_native_pyo3.abi3.so"
PACKAGE_SUFFIXES = (".py", ".pyi")


def record_hash(data: bytes) -> str:
    """Return the RECORD hash text (PEP 376) of the bytes."""
    digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=")
    return "sha256=" + digest.decode("ascii")


def build_module(root: Path) -> bytes:
    """Build the pyo3 cdylib offline and with the lock file, and return its bytes."""
    manifest = root / "python" / "pyo3" / "Cargo.toml"
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR", root / "target" / "pyo3"))
    command = [
        "cargo",
        "build",
        "--offline",
        "--locked",
        "--release",
        "--manifest-path",
        str(manifest),
        "--target-dir",
        str(target_dir),
    ]
    subprocess.run(command, check=True)
    return (target_dir / "release" / "lib_native_pyo3.so").read_bytes()


def metadata_text(project: dict[str, object], readme: str) -> str:
    """Return the METADATA file text (core metadata 2.4) of the project table."""
    lines = [
        "Metadata-Version: 2.4",
        f"Name: {project['name']}",
        f"Version: {project['version']}",
        f"Summary: {project['description']}",
        f"License-Expression: {project['license']}",
        f"Requires-Python: {project['requires-python']}",
    ]
    lines += [f"License-File: {name}" for name in project.get("license-files", [])]
    lines += [f"Classifier: {name}" for name in project.get("classifiers", [])]
    urls = project.get("urls", {})
    lines += [f"Project-URL: {key}, {value}" for key, value in urls.items()]
    lines.append("Description-Content-Type: text/markdown")
    return "\n".join(lines) + "\n\n" + readme


def package_files(python_dir: Path) -> list[tuple[str, bytes]]:
    """Return the ctypes layer: the Python files, py.typed and pyrmextreme/_lib/*."""
    package_dir = python_dir / PACKAGE
    files: list[tuple[str, bytes]] = []
    for path in sorted(package_dir.iterdir()):
        if path.is_file() and (
            path.suffix in PACKAGE_SUFFIXES or path.name == "py.typed"
        ):
            files.append((f"{PACKAGE}/{path.name}", path.read_bytes()))
    lib_dir = package_dir / "_lib"
    if lib_dir.is_dir():
        files += [
            (f"{PACKAGE}/_lib/{path.name}", path.read_bytes())
            for path in sorted(lib_dir.iterdir())
            if path.is_file()
        ]
    return files


def main(argv: list[str]) -> int:
    """Build the wheel into the output folder and print its path."""
    if len(argv) != 3:
        sys.stderr.write(__doc__ or "")
        return 2
    root = Path(argv[1]).resolve()
    out_dir = Path(argv[2]).resolve()
    python_dir = root / "python"
    pyproject = tomllib.loads(
        (python_dir / "pyproject.toml").read_text(encoding="utf-8")
    )
    project = pyproject["project"]
    maturin = pyproject["tool"]["maturin"]
    if (
        maturin["module-name"] != f"{PACKAGE}._native_pyo3"
        or maturin["bindings"] != "pyo3"
    ):
        sys.stderr.write(
            "python/pyproject.toml [tool.maturin] does not name the pyo3 module\n"
        )
        return 1
    name, version = project["name"], project["version"]
    platform = sysconfig.get_platform().replace("-", "_").replace(".", "_")
    tag = f"cp311-abi3-{platform}"
    dist_info = f"{name}-{version}.dist-info"
    readme = (python_dir / project["readme"]).read_text(encoding="utf-8")

    files = package_files(python_dir)
    files.append((f"{PACKAGE}/{MODULE_FILE}", build_module(root)))
    files += [
        (
            f"{dist_info}/licenses/{license_name}",
            (python_dir / license_name).read_bytes(),
        )
        for license_name in project.get("license-files", [])
    ]
    files.append(
        (f"{dist_info}/METADATA", metadata_text(project, readme).encode("utf-8"))
    )
    wheel_text = (
        "Wheel-Version: 1.0\n"
        "Generator: tools/build_wheel_offline.py\n"
        "Root-Is-Purelib: false\n"
        f"Tag: {tag}\n"
    )
    files.append((f"{dist_info}/WHEEL", wheel_text.encode("utf-8")))
    record = "".join(
        f"{path},{record_hash(data)},{len(data)}\n" for path, data in files
    )
    record += f"{dist_info}/RECORD,,\n"
    files.append((f"{dist_info}/RECORD", record.encode("utf-8")))

    out_dir.mkdir(parents=True, exist_ok=True)
    wheel_path = out_dir / f"{name}-{version}-{tag}.whl"
    with zipfile.ZipFile(wheel_path, "w", compression=zipfile.ZIP_DEFLATED) as wheel:
        for path, data in files:
            info = zipfile.ZipInfo(path, date_time=(1980, 1, 1, 0, 0, 0))
            info.external_attr = (0o755 if path.endswith(".so") else 0o644) << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            wheel.writestr(info, data)
    sys.stdout.write(f"{wheel_path}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
