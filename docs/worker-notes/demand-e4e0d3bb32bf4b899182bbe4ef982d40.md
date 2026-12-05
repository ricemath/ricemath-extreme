Plan: one Node script excel/tools/addin.mjs (functions-json, check-manifest, build), register.ts, functions.html, manifest.xml, tests.
Why: gate steps (a), (d), (f) already call the script when present.
Tests are written in the same commit as the code and run before the gate.
