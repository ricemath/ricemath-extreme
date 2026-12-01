# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the fixture rule, the one-file-set-per-row
rule and the citation rule. They apply to every task here and override convenience.

Short form: never type a fixture value or a method constant; never read Numerical Recipes, GSL, the R
packages ismev, evd, extRemes or lmom, lmoments3 or other GPL/LGPL code; do not write scipy code from
memory; a function row edits only its own module, test and spec files; put a new file in a folder, never
in the repository root; follow lint standard v1 (`tools/lint/`); never write a citation locator you did
not read; this repository has no Python tests (prove each criterion with Rust tests); do not publish or
push; keep `tools/gate.sh` green (`GATE GREEN`).
