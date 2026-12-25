# Methods of src/likelihood

## gev_log_likelihood

What it calculates: The log-likelihood of a sample under a GEV.

Equation: sum_i( -ln(scale) - (1 + xi) L_i - exp(-L_i) ).

Steps: Check data (n >= 1) and parameters; sum the log density in data order; a value outside the support gives NoValue.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: For independent observations the likelihood is the product of the densities, so the log-likelihood is the sum of the log densities. The log density is the one of gev_ln_pdf.

## gpd_log_likelihood

What it calculates: The log-likelihood of a sample above a threshold under a GPD.

Equation: sum_i( -ln(scale) - (1 + xi) L_i ), z_i = (x_i - threshold)/scale.

Steps: Check data, threshold, scale, shape; sum the log density in data order; a value outside the support gives NoValue.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: For independent observations the log-likelihood is the sum of the log densities of gpd_ln_pdf.

## gev_r_largest_log_likelihood

What it calculates: The r-largest log-likelihood of blocks of r descending values under a GEV.

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order; with r = 1 the first equals gev_log_likelihood.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.

## point_process_log_likelihood

What it calculates: The point-process log-likelihood of the exceedances of a threshold over a number of blocks.

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.

## gev_score

What it calculates: The gradient of the GEV log-likelihood in (loc, scale, shape).

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.

## gev_observed_information

What it calculates: The negative Hessian of the GEV log-likelihood.

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.

## gpd_score

What it calculates: The gradient of the GPD log-likelihood in (scale, shape).

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.

## gpd_observed_information

What it calculates: The negative Hessian of the GPD log-likelihood.

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.
