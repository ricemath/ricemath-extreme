Gate red only on prettier check of excel/src/functions.ts. Plan: run prettier --write on that file, commit.
- prettier is not installed (not on PATH, not in excel/node_modules, npx --no-install fails, no network). Could not run --write.
- The only code line over 100 columns is excel/src/functions.ts:531, already under // prettier-ignore. Other long lines are JSDoc comments, which prettier leaves alone. I found no offending line by inspection, so I made no blind edit.
- Needs: run `prettier --config excel/package.json --write excel/src/functions.ts` where prettier 3.x exists.
