# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | `wasm/` crate, calls 4-6, 15-28, 31-38 | done |
| 2 | the other calls | open |
| 3 | JavaScript wrapper | open |
| 4 | gate step: types check, fixture replay | open |
| 5 | document and example | open |

## Module ABI

The module has no import and no wasm-bindgen. All lists are `f64`; the `f32` call rounds each
argument to `f32`. An integer wider than 53 bits travels as its bit pattern in an `f64` slot.

Call order: `rm_extreme_wasm_args(count)` sizes the argument list and returns its address; write
the arguments there; call `rm_extreme_wasm_call(function)` or `rm_extreme_wasm_call_f32(function)`;
read the status; read `rm_extreme_wasm_result_len()` values at `rm_extreme_wasm_result_ptr()`.
Other exports: `rm_extreme_wasm_error_ptr` (the error record, the detail struct of
`docs/c-api.md`), `rm_extreme_wasm_function_count`, `rm_extreme_wasm_function_name(function)`,
`rm_extreme_wasm_status_name(status)`, `rm_extreme_wasm_version`. Addresses are `u32`.

Status: 0 is success; the C code of a core error (`docs/c-api.md`); 100 (`bad_call`) is a wrong
argument count, an unknown number, a number that a later part adds, or more than 16777216 values.
The result list is empty after an error.

A data slice is the rest of the argument list. A result struct gives its fields in order; a
matrix gives its rows.

| No. | Function | Arguments | Result |
| --- | --- | --- | --- |
| 4 | `gpd_fit_mle` | threshold, data | loc, scale, shape |
| 5 | `gev_log_likelihood` | loc, scale, shape, data | 1 value |
| 6 | `gpd_log_likelihood` | threshold, scale, shape, data | 1 value |
| 15-19 | `gev_pdf`, `gev_ln_pdf`, `gev_cdf`, `gev_sf`, `gev_quantile` | x (p), loc, scale, shape | 1 value |
| 20-24 | `gpd_pdf`, `gpd_ln_pdf`, `gpd_cdf`, `gpd_sf`, `gpd_quantile` | x (p), loc, scale, shape | 1 value |
| 25-28 | `gev_mean`, `gev_variance`, `gpd_mean`, `gpd_variance` | loc, scale, shape | 1 value |
| 31 | `gpd_profile_log_likelihood` | threshold, shape, data | 2 values |
| 32 | `gpd_shape_profile_interval` | threshold, critical, data | 2 values |
| 33 | `gev_r_largest_log_likelihood` | r, loc, scale, shape, data | 1 value |
| 34 | `point_process_log_likelihood` | threshold, blocks, loc, scale, shape, data | 1 value |
| 35, 36 | `gev_score`, `gev_observed_information` | loc, scale, shape, data | 3, 9 values |
| 37, 38 | `gpd_score`, `gpd_observed_information` | threshold, scale, shape, data | 2, 4 values |
