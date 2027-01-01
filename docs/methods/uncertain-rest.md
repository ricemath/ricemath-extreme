# Measured sample sums and means

## gev_log_likelihood_u

Derivation: Differentiate `gev_log_likelihood` with respect to independent observations and shared scalar parameters. Add squared slope times standard deviation contributions; effects of a shared parameter are summed before squaring.

Steps: Copy observation values into the caller workspace. Call the plain function for the value, without changing its arithmetic. For likelihoods, use checked central differences for shared scalar parameters, and the analytic observation slope `(tail - (1 + shape)) / (scale * (1 + shape * z))`, where tail is zero except for each GEV block's final observation, where it is `exp(-L)`. For mean excess, fixed-set observation slopes are `1/count` and the threshold slope is `-1`; reject a measured observation on the threshold.

Precision: f64 first-order independent-input propagation. Likelihood parameter slopes require agreement of both sides and two step widths; a domain edge uses one side. Large uncertainty can cross a support, ordering or exceedance boundary; use caller Monte Carlo for that nonlinear regime. Covariances are not accepted by these forms.

Validation: `tests/uncertain_rest.rs` checks analytic derivatives and bit-identical plain values. No outside source text was read.

## gpd_log_likelihood_u

Derivation: Differentiate `gpd_log_likelihood` with respect to independent observations and shared scalar parameters. Add squared slope times standard deviation contributions; effects of a shared parameter are summed before squaring.

Steps: Copy observation values into the caller workspace. Call the plain function for the value, without changing its arithmetic. For likelihoods, use checked central differences for shared scalar parameters, and the analytic observation slope `(tail - (1 + shape)) / (scale * (1 + shape * z))`, where tail is zero except for each GEV block's final observation, where it is `exp(-L)`. For mean excess, fixed-set observation slopes are `1/count` and the threshold slope is `-1`; reject a measured observation on the threshold.

Precision: f64 first-order independent-input propagation. Likelihood parameter slopes require agreement of both sides and two step widths; a domain edge uses one side. Large uncertainty can cross a support, ordering or exceedance boundary; use caller Monte Carlo for that nonlinear regime. Covariances are not accepted by these forms.

Validation: `tests/uncertain_rest.rs` checks analytic derivatives and bit-identical plain values. No outside source text was read.

## gev_r_largest_log_likelihood_u

Derivation: Differentiate `gev_r_largest_log_likelihood` with respect to independent observations and shared scalar parameters. Add squared slope times standard deviation contributions; effects of a shared parameter are summed before squaring.

Steps: Copy observation values into the caller workspace. Call the plain function for the value, without changing its arithmetic. For likelihoods, use checked central differences for shared scalar parameters, and the analytic observation slope `(tail - (1 + shape)) / (scale * (1 + shape * z))`, where tail is zero except for each GEV block's final observation, where it is `exp(-L)`. For mean excess, fixed-set observation slopes are `1/count` and the threshold slope is `-1`; reject a measured observation on the threshold.

Precision: f64 first-order independent-input propagation. Likelihood parameter slopes require agreement of both sides and two step widths; a domain edge uses one side. Large uncertainty can cross a support, ordering or exceedance boundary; use caller Monte Carlo for that nonlinear regime. Covariances are not accepted by these forms.

Validation: `tests/uncertain_rest.rs` checks analytic derivatives and bit-identical plain values. No outside source text was read.

## point_process_log_likelihood_u

Derivation: Differentiate `point_process_log_likelihood` with respect to independent observations and shared scalar parameters. Add squared slope times standard deviation contributions; effects of a shared parameter are summed before squaring.

Steps: Copy observation values into the caller workspace. Call the plain function for the value, without changing its arithmetic. For likelihoods, use checked central differences for shared scalar parameters, and the analytic observation slope `(tail - (1 + shape)) / (scale * (1 + shape * z))`, where tail is zero except for each GEV block's final observation, where it is `exp(-L)`. For mean excess, fixed-set observation slopes are `1/count` and the threshold slope is `-1`; reject a measured observation on the threshold.

Precision: f64 first-order independent-input propagation. Likelihood parameter slopes require agreement of both sides and two step widths; a domain edge uses one side. Large uncertainty can cross a support, ordering or exceedance boundary; use caller Monte Carlo for that nonlinear regime. Covariances are not accepted by these forms.

Validation: `tests/uncertain_rest.rs` checks analytic derivatives and bit-identical plain values. No outside source text was read.

## mean_excess_u

Derivation: Differentiate `mean_excess` with respect to independent observations and shared scalar parameters. Add squared slope times standard deviation contributions; effects of a shared parameter are summed before squaring.

Steps: Copy observation values into the caller workspace. Call the plain function for the value, without changing its arithmetic. For likelihoods, use checked central differences for shared scalar parameters, and the analytic observation slope `(tail - (1 + shape)) / (scale * (1 + shape * z))`, where tail is zero except for each GEV block's final observation, where it is `exp(-L)`. For mean excess, fixed-set observation slopes are `1/count` and the threshold slope is `-1`; reject a measured observation on the threshold.

Precision: f64 first-order independent-input propagation. Likelihood parameter slopes require agreement of both sides and two step widths; a domain edge uses one side. Large uncertainty can cross a support, ordering or exceedance boundary; use caller Monte Carlo for that nonlinear regime. Covariances are not accepted by these forms.

Validation: `tests/uncertain_rest.rs` checks analytic derivatives and bit-identical plain values. No outside source text was read.
