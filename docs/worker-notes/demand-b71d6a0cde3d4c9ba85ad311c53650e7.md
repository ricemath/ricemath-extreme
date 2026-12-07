# demand-b71d6a0cde3d4c9ba85ad311c53650e7 attempt notes
Plan: fix the post-check lint findings in tools/build_wheel_offline.py (pyright object typing,
vulture unused ZipInfo attributes, refurb FURB143), then run tools/gate.sh to confirm GATE GREEN.
Why: the review failed because maturin is missing; the offline builder already fixes that, only lint is red.
