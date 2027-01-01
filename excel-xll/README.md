# Excel XLL add-in

The XLL provides native worksheet functions for 64-bit Excel on Windows.
See [the XLL guide](../docs/excel-xll.md) for installation, builds and the function table.

`=EXTREME.VERSION()` takes no arguments and returns the linked C library version as text.
The version is obtained from `rm_extreme_version`, so it follows the library used to build the add-in.

The C harness in `tests/harness.c` checks registration and compares repeated version calls
with the linked C library. It also replays the numerical functions against generated reference results.
