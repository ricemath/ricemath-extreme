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

Derivation: Point process of the exceedances of a high level: the number of points above x in one block is Poisson with the mean L(x) = (1 + xi z)^(-1/xi), z = (x - loc)/scale (so that exp(-L(x)) is the GEV distribution function, the probability of no point above x). The intensity of points at x is -L'(x) = (1/scale) t^(-1/xi - 1) = (1/scale) L^(1 + xi), t = 1 + xi z. The r largest values x_1 >= ... >= x_r of one block have the joint density exp(-L(x_r)) prod_i (-L'(x_i)): the point process has no point above x_r after the r-th point is counted, and each of the r points has the intensity -L'(x_i). The log is -L(x_r) + sum_i ( -ln(scale) - (1 + xi) L_i ) with with t_i = 1 + xi z_i and L_i = ln(t_i)/xi (so L(x_i) = exp(-L_i)), summed over the blocks. For r = 1 the term is -L(x_1) - ln(scale) - (1 + xi) L_1, which is the GEV log density of gev_ln_pdf, so the value equals gev_log_likelihood. The data are given block by block in descending order; each value must lie in the support.

## point_process_log_likelihood

What it calculates: The point-process log-likelihood of the exceedances of a threshold over a number of blocks.

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: Point process of the exceedances of a high level: the number of points above x in one block is Poisson with the mean L(x) = (1 + xi z)^(-1/xi), z = (x - loc)/scale (so that exp(-L(x)) is the GEV distribution function, the probability of no point above x). The intensity of points at x is -L'(x) = (1/scale) t^(-1/xi - 1) = (1/scale) L^(1 + xi), t = 1 + xi z. For n_b blocks, the points above the threshold u are a Poisson process with the mean n_b L(u) and the density -L'(x_i)/L(u) for each point. The log-likelihood of the whole set is -n_b L(u) + sum_i ln(-L'(x_i)) = where with t_i = 1 + xi z_i and L_i = ln(t_i)/xi, ln(-L'(x_i)) = -ln(scale) - (1 + xi) L_i, so the code form is -blocks L(u) + sum( -ln(scale) - (1 + xi) L_i ) with the same L_i; the threshold term is L(u) = exp(-L_u). With no points the value is -blocks L(u). Both u and every point must be in the support (NoValue otherwise), every point must be above u.

## gev_score

What it calculates: The gradient of the GEV log-likelihood in (loc, scale, shape).

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The log-likelihood of the data is l = sum_i ( -ln(scale) - (1 + xi) L_i - exp(-L_i) ) with z_i = (x_i - loc)/scale, t_i = 1 + xi z_i and L_i = ln(t_i)/xi, derived in gev_log_likelihood. The score is the vector of the first derivatives in (loc, scale, xi). By the chain rule through z and t: d t/d loc = -xi/scale, d t/d scale = -xi z/scale, d t/d xi = z; and l_i depends on the parameters through t_i = 1 + xi z_i, whose derivative of ln t_i is (d t_i)/t_i, with the extra explicit dependence on xi through 1/xi in L_i and (1 + xi). Each of the three terms is summed over the data in data order. At xi = 0 the Gumbel limit is used. The code was tested against central differences of gev_log_likelihood.

## gev_observed_information

What it calculates: The negative Hessian of the GEV log-likelihood.

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The log-likelihood of the data is l = sum_i ( -ln(scale) - (1 + xi) L_i - exp(-L_i) ) with z_i = (x_i - loc)/scale, t_i = 1 + xi z_i and L_i = ln(t_i)/xi, derived in gev_log_likelihood. The observed information is the minus Hessian, the matrix of the minus second derivatives of l in (loc, scale, xi), by the chain rule through z and t as in gev_score: the second derivatives of t are d2 t/(d loc d scale) = -xi/scale^2 * (-1) = xi/scale^2 only through z, d2 t/(d loc d xi) = -1/scale, d2 t/(d scale d xi) = -z/scale, d2 t/(d scale)^2 = 2 xi z/scale^2; each derivative of l_i is differentiated again by the product rule, and the sums are taken in data order. The matrix is symmetric. The code was tested against central differences of gev_score.

## gpd_score

What it calculates: The gradient of the GPD log-likelihood in (scale, shape).

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The log-likelihood of the excesses is l = sum_i ( -ln(scale) - (1 + xi) L_i ) with z_i = (x_i - threshold)/scale, t_i = 1 + xi z_i and L_i = ln(t_i)/xi, derived in gpd_log_likelihood. The score is the vector of the first derivatives in (scale, xi). By the chain rule: d t/d scale = -xi z/scale, d t/d xi = z, with the explicit dependence on xi through 1/xi and (1 + xi). Each term is summed in data order; at xi = 0 the exponential limit is used. The code was tested against central differences of gpd_log_likelihood.

## gpd_observed_information

What it calculates: The negative Hessian of the GPD log-likelihood.

Equation: See the rustdoc of the function; the sum is over the data in order.

Steps: Check the data and parameters, then sum the terms in data order.

Range and errors: Errors: InvalidInput, NoValue.

Derivation: The log-likelihood of the excesses is l = sum_i ( -ln(scale) - (1 + xi) L_i ) with z_i = (x_i - threshold)/scale, t_i = 1 + xi z_i and L_i = ln(t_i)/xi, derived in gpd_log_likelihood. The observed information is the minus Hessian of l in (scale, xi): the derivatives of the score of gpd_score are taken once more by the product rule and the chain rule through z and t, summed in data order. The matrix is symmetric. The code was tested against central differences of gpd_score.
