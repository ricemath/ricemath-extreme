# Batch benchmarks

Measured on 2026-12-14 with an Intel Xeon E5-2699 v4 (Broadwell) processor.
The selected kernel was AVX2. The compiler was rustc 1.100.1
(20ddd0171 2026-11-25), on x86_64 Linux. No target CPU flags were set.
The standard library and the `simd` feature were enabled.

Run this command from the repository root:

```sh
nice -n 10 cargo test --offline --locked --release -j 2 --bench batch --features simd -- --ignored --nocapture
```

The program uses the Rust test harness. It needs no benchmark dependency.
It prints the selected kernel and the table. It stops if SIMD is unavailable.
On ARM64 the same command measures NEON. NEON timings were not measured here.

Each time is the mean elapsed time for one whole slice, in nanoseconds.
Each measurement has one warm-up call, then repeats for at least 50 milliseconds.
Input allocation and output allocation are outside the timer.
Each loop writes the same output slice. `black_box` keeps the work in the loop.
The batch scalar column forces the scalar kernel through the public test hook.
The SIMD column restores normal kernel selection.
The program checks both batch outputs against the scalar bits after timing.

Inputs repeat 16 valid lanes. For lane index `i` modulo 16, level is
`4 + i/64`, location or threshold is `1 + i/64`, scale is `2 + i/64`,
and shape is `i/64`. Both `f32` and `f64` use these exact values.
Error lanes and scalar fallback lanes are not timed.

Gain is scalar batch time divided by SIMD batch time.
A gain below 1 means SIMD was slower.

| Function | Type | Lanes | Scalar loop ns | Scalar batch ns | SIMD batch ns | Gain |
|---|---|---|---|---|---|---|
| gpd_mean | f32 | 64 | 1007.01 | 1105.58 | 793.42 | 1.393 |
| gpd_variance | f32 | 64 | 957.00 | 1049.20 | 1068.70 | 0.982 |
| gpd_mean_excess | f32 | 64 | 1103.13 | 1227.00 | 751.89 | 1.632 |
| gpd_mean | f32 | 1000 | 13854.55 | 15441.02 | 12715.94 | 1.214 |
| gpd_variance | f32 | 1000 | 14211.89 | 15971.68 | 16006.31 | 0.998 |
| gpd_mean_excess | f32 | 1000 | 17186.94 | 18206.23 | 13247.18 | 1.374 |
| gpd_mean | f32 | 100000 | 1528556.67 | 1959163.77 | 1503892.32 | 1.303 |
| gpd_variance | f32 | 100000 | 1597616.84 | 1867325.93 | 1951501.19 | 0.957 |
| gpd_mean_excess | f32 | 100000 | 2029412.44 | 2113005.38 | 1525756.91 | 1.385 |
| gpd_mean | f64 | 64 | 910.51 | 1192.80 | 641.99 | 1.858 |
| gpd_variance | f64 | 64 | 1025.65 | 1458.97 | 877.54 | 1.663 |
| gpd_mean_excess | f64 | 64 | 1109.81 | 1543.81 | 817.74 | 1.888 |
| gpd_mean | f64 | 1000 | 13296.37 | 19513.62 | 9105.17 | 2.143 |
| gpd_variance | f64 | 1000 | 14956.94 | 19040.42 | 10935.34 | 1.741 |
| gpd_mean_excess | f64 | 1000 | 15786.59 | 21481.68 | 10411.63 | 2.063 |
| gpd_mean | f64 | 100000 | 1244319.88 | 1947658.08 | 1027356.43 | 1.896 |
| gpd_variance | f64 | 100000 | 1599582.06 | 2076897.56 | 1287407.05 | 1.613 |
| gpd_mean_excess | f64 | 100000 | 1635658.74 | 2395844.10 | 1287794.87 | 1.860 |

Each cell is the median of five runs, run one after the other on a shared machine.
The table above was measured after the repair (2026-12-27, same processor and compiler).

## Cause and repair

Before the repair, the SIMD batch was slower than the scalar batch in 17 of 18 rows
(gain 0.54 to 1.09; the worst gain was 0.54, `gpd_variance` f64 at 100000 lanes).
The cause was cause (a) and (b) together. Each chunk went through a driver that copied
every element with `T::from_f64(x.to_f64())` into arrays, called a small AVX2 kernel
through memory for each chunk, and copied the arrays back. The arithmetic of one lane
is small, so the copies cost more than the vector operations.
The repair puts the whole loop in one `#[target_feature(enable = "avx2")]` function.
It loads the input slices directly, checks the full group with one vector compare and
a mask, and calls the scalar function only for a group with an invalid lane.
Results have the same bits as the scalar functions (no fused multiply-add, same order).

Kernels that use AVX2 on x86-64: `gpd_mean` and `gpd_mean_excess` for f32 and f64, and
`gpd_variance` for f64. `gpd_variance` for f32 was not faster than the plain loop at
1000 lanes after the repair (median gain over the loop 0.89), so it uses the scalar
kernel; the "SIMD batch" cells of its three rows measure the scalar kernel. NEON was
not measured here.

Before the repair (2026-12-14), all 18 rows, same columns, one run each:

| Before | Type | Lanes | Scalar loop ns | Scalar batch ns | SIMD batch ns | Gain |
|---|---|---|---|---|---|---|
| before gpd_mean | f32 | 64 | 1264.71 | 1557.36 | 2036.88 | 0.765 |
| before gpd_variance | f32 | 64 | 1397.47 | 1088.26 | 1322.65 | 0.823 |
| before gpd_mean_excess | f32 | 64 | 1067.67 | 1165.54 | 1271.37 | 0.917 |
| before gpd_mean | f32 | 1000 | 13777.98 | 17475.78 | 22228.15 | 0.786 |
| before gpd_variance | f32 | 1000 | 15749.37 | 16675.62 | 26743.06 | 0.624 |
| before gpd_mean_excess | f32 | 1000 | 19748.43 | 20729.74 | 29817.82 | 0.695 |
| before gpd_mean | f32 | 100000 | 1691972.60 | 2119865.67 | 2393391.57 | 0.886 |
| before gpd_variance | f32 | 100000 | 1378613.11 | 1453222.46 | 2303576.55 | 0.631 |
| before gpd_mean_excess | f32 | 100000 | 1522069.76 | 1637267.58 | 2519449.85 | 0.650 |
| before gpd_mean | f64 | 64 | 656.59 | 859.51 | 1076.06 | 0.799 |
| before gpd_variance | f64 | 64 | 723.16 | 816.12 | 1082.68 | 0.754 |
| before gpd_mean_excess | f64 | 64 | 860.25 | 1195.65 | 1254.59 | 0.953 |
| before gpd_mean | f64 | 1000 | 12274.82 | 11833.18 | 14591.34 | 0.811 |
| before gpd_variance | f64 | 1000 | 9998.11 | 13333.71 | 16968.19 | 0.786 |
| before gpd_mean_excess | f64 | 1000 | 9481.69 | 14815.19 | 19035.06 | 0.778 |
| before gpd_mean | f64 | 100000 | 1089944.96 | 1569019.25 | 1719833.43 | 0.912 |
| before gpd_variance | f64 | 100000 | 1476481.76 | 1066683.53 | 1974042.54 | 0.540 |
| before gpd_mean_excess | f64 | 100000 | 1389318.22 | 1876325.56 | 1721086.33 | 1.090 |

`benches/batch.rs::benchmark_table_has_all_measurements` checks all 18 rows,
the numeric columns, and the repeat command.
`benches/batch.rs::readme_explains_simd_feature` checks the README instructions.
The gate runs these checks without running the timing test.

## Plain scalar calls

Measured 2026-12-23 from library head `ddb893b02101c313be9a8d54e8bde309c04d20dc`.
Library sources are unchanged for this measurement. Both float widths use the default
`std` feature, the release profile, and no target CPU flags.

```sh
nice -n 10 cargo test --offline --locked --release -j 2 --bench plain_calls -- --ignored --nocapture
```

The three functions are the most frequently called scalar functions in the existing Rust
tests and examples: `gev_cdf` (26 call expressions), `gev_sf` (20), and
`gpd_mean_excess` (18). This counts direct function call expressions, including generic
calls, in `tests/**/*.rs` and `examples/**/*.rs`, excluding the new compatibility test.
It excludes array-input functions and indirect calls. It is a repository usage proxy;
there is no production caller telemetry.

Each function warms up for 1000 calls, then runs blocks of 1000 calls for at least
100 milliseconds. Reported nanoseconds per call are total elapsed time divided by the
call count. Inputs are x/level 3, location/threshold 1, scale 2, shape 0.2, rounded to
the caller type before timing. Inputs and the result pass through `black_box`.
Validation and function dispatch are included; setup and the warm-up are excluded.
Timer checks occur only between blocks. Results are descriptive, with no timing gate.
Scheduling and compiler changes can change these times.

| Function | Type | Nanoseconds per call |
|---|---|---|
| plain::gev_cdf | f32 | 84.99 |
| plain::gev_sf | f32 | 82.05 |
| plain::gpd_mean_excess | f32 | 10.94 |
| plain::gev_cdf | f64 | 95.66 |
| plain::gev_sf | f64 | 96.76 |
| plain::gpd_mean_excess | f64 | 10.78 |

`benches/plain_calls.rs` checks the six published rows and the repeat command.
The normal gate runs those checks and leaves the timing test ignored.
