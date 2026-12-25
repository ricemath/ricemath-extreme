# COBOL: `ricemath_extreme` through the C library

COBOL calls the C library with `CALL ... USING BY VALUE ... BY REFERENCE`. The copybooks in
`cobol/copy/` hold the status codes, the error detail and the result layouts. They are generated
by `python3 -I cobol/tools/gen.py` from the C header.

## Plain use

Read `cobol/example/quickstart.cob`. Copy `rmconst` and `rmdetail`, call a function, test the
status, and read the field and reason of `rm-extreme-error-detail` when it is not `RM-EXTREME-OK`.

```cobol
call "rm_extreme_gev_return_level" using by value period loc scale shape
    by reference level rm-extreme-error-detail returning rc
end-call
```

Build: `cobc -x -free -I cobol/copy quickstart.cob -lricemath_extreme_capi`.

## Uncertainty

An uncertain call is an addition. A plain call keeps its call, its result bits, its status and its
speed: nothing in this section changes it, and a program that does not copy `rmuncert` does not
depend on it.

Copy `rmuncert`. For each in-scope function it has an entry that ends in `-U`, for example
`RM-GEV-RETURN-LEVEL-U`. Each entry holds, in plain argument order, the `-VALUES`, their `-STD-DEVS`,
a row-major `-CORRELATION`, the output `-OUT-VALUE`, `-OUT-STD-DEV` and `-OUT-NOTE`, the `-GRADIENT`
(one number per input) and the input `-NAME` table. The call is the C `_propagate` function. Its
arrays are passed by reference. `OMITTED` is the null correlation: the inputs are independent.

Plain call and uncertain call, side by side:

```cobol
*> plain
call "rm_extreme_gev_return_level" using by value period loc scale shape
    by reference level rm-extreme-error-detail returning rc
end-call
*> uncertain: the same inputs in the same order, each with a deviation
call "rm_extreme_gev_return_level_propagate" using
    by reference rm-gev-return-level-u-values rm-gev-return-level-u-std-devs
    omitted rm-gev-return-level-u-out rm-gev-return-level-u-gradient
    rm-extreme-error-detail returning rc
end-call
```

A negative, infinite or NaN deviation gives status 7 (`RM-EXTREME-INVALID-STD-DEV`) and the field
`std_dev`; nothing is written. A note is 0 or `kind + 256 * (input position + 1)`; kind 1 is
`near_limit` (the result is complete and the status is 0), kind 2 is unavailable. Get the note
text with `CALL "rm_extreme_note_text" USING BY VALUE note RETURNING ptr` and
`SET ADDRESS OF text TO ptr`; the text is static and ends with a NUL. The propagate call gives the
kind only: to name the input, call again with one deviation at a time, as in
`cobol/example/uncertain.cob`. GnuCOBOL limits a dynamic call name to 31 characters, so write the
longer C names as literals.

Tests: `cargo test --test cobol_uncertainty` (needs `cobc` and the built C library).
