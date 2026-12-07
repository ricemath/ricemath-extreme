# demand-b71d6a0cde3d4c9ba85ad311c53650e7 (EXTREME-PYTHON-PYO3-PYRMEXTREME-3, rev 7)
Review finding: gate exits 1 because the wheel step needs the Python module maturin, which is not installed.
Plan: read the wheel step in tools/gate.sh, find how maturin can be made available offline
(maturin binary on PATH, cargo-installed, or a venv), fix the step so it is not SKIPPED and the gate is green.
- built tools/build_wheel_offline.py as fallback wheel builder; gate uses it when maturin is missing; running full gate next
- 2026-12-07T22:36:47Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-b71d6a0cde3d4c9ba85ad311c53650e7.md, tools/build_wheel_offline.py, tools/gate.sh.
- 2026-12-07T22:37:47Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-b71d6a0cde3d4c9ba85ad311c53650e7.md, tools/build_wheel_offline.py, tools/gate.sh.
- 2026-12-07T22:38:47Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-b71d6a0cde3d4c9ba85ad311c53650e7.md, tools/build_wheel_offline.py, tools/gate.sh.
- 2026-12-07T22:39:48Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-b71d6a0cde3d4c9ba85ad311c53650e7.md, tools/build_wheel_offline.py, tools/gate.sh.
- 2026-12-07T22:40:48Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-b71d6a0cde3d4c9ba85ad311c53650e7.md, tools/build_wheel_offline.py, tools/gate.sh.
- 2026-12-07T22:41:49Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/worker-notes/demand-b71d6a0cde3d4c9ba85ad311c53650e7.md, tools/build_wheel_offline.py, tools/gate.sh.
- 2026-12-07T22:42:49Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/worker-notes/demand-b71d6a0cde3d4c9ba85ad311c53650e7.md, tools/build_wheel_offline.py, tools/gate.sh.
- 2026-12-07T22:43:50Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/worker-notes/demand-b71d6a0cde3d4c9ba85ad311c53650e7.md, tools/build_wheel_offline.py, tools/gate.sh.
- gate GREEN (exit 0); wheel step built with offline builder, 7 passed (replay + import switch); docs/python.md note added; final commit
