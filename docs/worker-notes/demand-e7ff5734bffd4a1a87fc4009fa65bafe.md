Goal: clear the gate failure "prettier --check" warning on excel/src/functions.ts (printWidth 100, trailingComma all).
Tried: prettier is not installed on this machine (not on PATH, none in /usr/local/lib/node_modules), so --write could not run.
Checked by hand: every non-comment line is within 100 columns, no tabs or trailing whitespace, and every signature and call wrap matches Prettier's width rule. No mismatch found; no source change made.
Left: run `prettier --config excel/package.json --write excel/src/functions.ts` where prettier exists and commit the diff.
