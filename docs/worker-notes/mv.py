import re

p = "python/ricemath_extreme/__init__.py"
s = open(p).read()
s = s.replace("    *PUBLIC,\n]", "    *list(PUBLIC),\n]")
open(p, "w").write(s)
p = "python/ricemath_extreme/_functions.py"
s = open(p).read()
s = s.replace("def call(*args: Any, **kwargs: Any) -> Any:", "def call(*args: object, **kwargs: object) -> object:")
s = s.replace("        values: list[Any] = []", "        values: list[object] = []")
s = s.replace("for v in value]", "for v in value]  # type: ignore[attr-defined]")
open(p, "w").write(s)
p = "python/ricemath_extreme/_native.py"
s = open(p).read()
s = s.replace('"""The ctypes argument types', '"""Return the ctypes argument types')
open(p, "w").write(s)
p = "python/tests/test_part1.py"
s = open(p).read()
s = s.replace('"""The function names of', '"""Return the function names of')
names = [
    "test_every_function_of_the_row_is_replayed",
    "test_bits_of_the_rust_core",
    "test_error_classes",
    "test_stub_names_and_parameters",
    "test_version_is_the_crate_version",
    "test_missing_library_fails_the_import",
]
for n in names:
    s = re.sub(
        r"(def %s\(.*?\) -> None:\n)" % n,
        lambda m, n=n: m.group(1) + '    """Check %s."""\n' % n.replace("test_", "").replace("_", " "),
        s,
        count=1,
        flags=re.S,
    )
open(p, "w").write(s)
p = "python/ricemath_extreme/__init__.pyi"
s = open(p).read()
if s.startswith('"""'):
    s = s.split("\n", 2)[2]
open(p, "w").write(s)
