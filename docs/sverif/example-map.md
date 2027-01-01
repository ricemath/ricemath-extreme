# Example-to-item map (D6.1, D6.2)

Every public item of the crate has at least one compiling Rust example. The Rust column names
either the doctest in the module file of a function (the function documentation shows
`name::<f32>` and `name::<f64>`) or a test in `tests/doc_examples.rs`. The binding columns name a
text that occurs in the binding example file; `-` means that example does not show the item.
`tools/gate.sh` compiles and runs each binding example:

| Binding | Example file | Gate step |
|---|---|---|
| C | `capi/examples/example.c` | compiled with `-Werror`, static and shared, output compared with `docs/c-api.md` |
| Node | `wasm/js/example.mjs` | run with `node`, output compared with `docs/wasm.md` |
| Go | `go/example_test.go` | `go test -race ./...` runs the `Example` functions and checks their output |
| ctypes | `python/examples/example.py` | `python/tests/test_example.py` runs it under pytest |

Types, fields and constants state `Range:`, `Unit:` and `Provenance:` in their Rust documentation;
each variant of `Error` states its meaning. `tests/doc_examples.rs` checks the documentation, this
map and the example files (`public_items_document_range_unit_and_provenance`,
`example_map_covers_every_public_item`).

| Item | Rust | C | Node | Go | ctypes |
|---|---|---|---|---|---|
| `gev_cdf` | doctest `src/gev.rs` | `rm_extreme_gev_cdf(` | `.gevCdf(` | - | `rx.gev_cdf(` |
| `gev_fit_mle` | doctest `src/gev_mle.rs` | - | - | - | - |
| `gev_fit_pwm` | doctest `src/pwm_fit.rs` | `rm_extreme_gev_fit_pwm(` | - | - | `rx.gev_fit_pwm(` |
| `gev_l_kurtosis` | doctest `src/lmoments.rs` | - | - | - | - |
| `gev_l_moments` | doctest `src/lmoments.rs` | `rm_extreme_gev_l_moments(` | - | - | `rx.gev_l_moments(` |
| `gev_ln_pdf` | doctest `src/gev.rs` | - | - | `extreme.GevLnPdf(` | - |
| `gev_log_likelihood` | doctest `src/likelihood.rs` | - | - | - | - |
| `gev_mean` | doctest `src/moments.rs` | `rm_extreme_gev_mean(` | - | `extreme.GevMean(` | `rx.gev_mean(` |
| `gev_observed_information` | doctest `src/likelihood.rs` | - | - | - | - |
| `gev_pdf` | doctest `src/gev.rs` | - | `.gevPdf(` | `extreme.GevPdf(` | - |
| `gev_quantile` | doctest `src/gev.rs` | `rm_extreme_gev_quantile(` | - | - | `rx.gev_quantile(` |
| `gev_r_largest_log_likelihood` | doctest `src/likelihood.rs` | - | - | - | - |
| `gev_return_level` | doctest `src/return_level.rs` | `rm_extreme_gev_return_level(` | `.gevReturnLevel(` | - | `rx.gev_return_level(` |
| `gev_return_level_gradient` | doctest `src/return_level.rs` | `rm_extreme_gev_return_level_gradient(` | - | - | `rx.gev_return_level_gradient(` |
| `gev_return_level_interval` | doctest `src/return_level.rs` | - | - | - | - |
| `gev_return_level_variance` | doctest `src/return_level.rs` | `rm_extreme_gev_return_level_variance(` | - | - | `rx.gev_return_level_variance(` |
| `gev_return_period` | doctest `src/return_level.rs` | - | - | - | - |
| `gev_score` | doctest `src/likelihood.rs` | - | - | - | - |
| `gev_sf` | doctest `src/gev.rs` | - | - | - | - |
| `gev_variance` | doctest `src/moments.rs` | - | - | - | - |
| `gpd_cdf` | doctest `src/gpd.rs` | - | - | - | - |
| `gpd_fit_mle` | doctest `src/gpd_mle.rs` | - | - | `extreme.GpdFitMle(` | - |
| `gpd_fit_pwm` | doctest `src/pwm_fit.rs` | - | - | - | - |
| `gpd_l_kurtosis` | doctest `src/lmoments.rs` | - | - | - | - |
| `gpd_l_moments` | doctest `src/lmoments.rs` | - | - | - | - |
| `gpd_ln_pdf` | doctest `src/gpd.rs` | - | - | - | - |
| `gpd_log_likelihood` | doctest `src/likelihood.rs` | - | - | - | - |
| `gpd_mean` | doctest `src/moments.rs` | - | - | - | - |
| `gpd_mean_excess` | doctest `src/threshold.rs` | - | - | - | - |
| `gpd_observed_information` | doctest `src/likelihood.rs` | - | - | - | - |
| `gpd_pdf` | doctest `src/gpd.rs` | - | - | `extreme.GpdPdf(` | - |
| `gpd_profile_log_likelihood` | doctest `src/gpd_mle.rs` | - | - | - | - |
| `gpd_quantile` | doctest `src/gpd.rs` | - | `.gpdQuantile(` | - | - |
| `gpd_return_level` | doctest `src/return_level.rs` | - | - | - | - |
| `gpd_return_level_gradient` | doctest `src/return_level.rs` | - | - | - | - |
| `gpd_return_level_interval` | doctest `src/return_level.rs` | - | - | - | - |
| `gpd_return_level_variance` | doctest `src/return_level.rs` | - | - | - | - |
| `gpd_return_period` | doctest `src/return_level.rs` | - | - | - | - |
| `gpd_score` | doctest `src/likelihood.rs` | - | - | - | - |
| `gpd_sf` | doctest `src/gpd.rs` | - | - | - | - |
| `gpd_shape_profile_interval` | doctest `src/gpd_mle.rs` | - | - | - | - |
| `gpd_variance` | doctest `src/moments.rs` | - | - | - | - |
| `hill_estimator` | doctest `src/threshold.rs` | - | - | - | - |
| `intervals_extremal_index` | doctest `src/threshold.rs` | - | - | - | - |
| `mean_excess` | doctest `src/threshold.rs` | `rm_extreme_mean_excess(` | `.meanExcess(` | - | `rx.mean_excess(` |
| `moment_estimator` | doctest `src/threshold.rs` | - | - | - | - |
| `pickands_estimator` | doctest `src/threshold.rs` | - | - | - | - |
| `point_process_log_likelihood` | doctest `src/likelihood.rs` | - | - | - | - |
| `runs_cluster_count` | doctest `src/threshold.rs` | - | - | - | - |
| `runs_extremal_index` | doctest `src/threshold.rs` | - | - | - | - |
| `sample_l_moments` | doctest `src/sample.rs` | `rm_extreme_sample_l_moments(` | `.sampleLMoments(` | - | `rx.sample_l_moments(` |
| `Params` | `public_types_fields_and_constants_example` | `rm_extreme_params` | - | - | `fit.loc` |
| `Params.loc` | `public_types_fields_and_constants_example` | `.loc` | - | - | `fit.loc` |
| `Params.scale` | `public_types_fields_and_constants_example` | `.scale` | - | - | `fit.scale` |
| `Params.shape` | `public_types_fields_and_constants_example` | `.shape` | - | - | `fit.shape` |
| `LMoments` | `public_types_fields_and_constants_example` | `rm_extreme_l_moments` | `sampleLMoments(` | - | `lm.l1` |
| `LMoments.l1` | `public_types_fields_and_constants_example` | `.l1` | - | - | `lm.l1` |
| `LMoments.l2` | `public_types_fields_and_constants_example` | `.l2` | - | - | `lm.l2` |
| `LMoments.l3` | `public_types_fields_and_constants_example` | `.l3` | - | - | `lm.l3` |
| `LMoments.t3` | `public_types_fields_and_constants_example` | `.t3` | - | - | `lm.t3` |
| `Error` | `public_types_fields_and_constants_example` | `rm_extreme_error_kind(` | `ExtremeError` | `extreme.NoValueError` | `rx.NoValueError` |
| `Error::InvalidInput` | `public_types_fields_and_constants_example` | - | `error.input` | `extreme.ErrInvalidInput` | `rx.InvalidInputError` |
| `Error::InvalidInput.name` | `public_types_fields_and_constants_example` | `field` | `error.input` | - | `error.name` |
| `Error::InvalidInput.reason` | `public_types_fields_and_constants_example` | `reason` | `error.reason` | - | `error.reason` |
| `Error::NoValue` | `public_types_fields_and_constants_example` | `RM_EXTREME_NO_VALUE` | - | `extreme.ErrNoValue` | `rx.NoValueError` |
| `Error::NoValue.reason` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Error::NoConvergence` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Error::NoConvergence.reason` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float` | `public_types_fields_and_constants_example` | `rm_extreme_gev_quantile_f32(` | `module.f32` | - | `rx.gev_quantile_f32(` |
| `VERSION` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::ZERO` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::ONE` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::TWO` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::HALF` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::NAN` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::INFINITY` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::EPSILON` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::MAX` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::MIN_POSITIVE` | `public_types_fields_and_constants_example` | - | - | - | - |
| `Float::MANTISSA_DIGITS` | `public_types_fields_and_constants_example` | - | - | - | - |
| `gpd_mean_batch` | doctest `src/batch.rs` | - | - | - | - |
| `gpd_variance_batch` | doctest `src/batch.rs` | - | - | - | - |
| `gpd_mean_excess_batch` | doctest `src/batch.rs` | - | - | - | - |

| `gev_log_likelihood_u` | `measured_sample_examples` | - | - | - | - |
| `gpd_log_likelihood_u` | `measured_sample_examples` | - | - | - | - |
| `gev_r_largest_log_likelihood_u` | `measured_sample_examples` | - | - | - | - |
| `point_process_log_likelihood_u` | `measured_sample_examples` | - | - | - | - |
| `mean_excess_u` | `measured_sample_examples` | - | - | - | - |
