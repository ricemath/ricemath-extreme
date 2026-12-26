# Methods of src/lmoments

## gev_l_moments

What it calculates: The L-moments l1, l2, l3 and the L-skewness t3 of a GEV curve.

Equation: l1 = loc + scale (Gamma(1 - xi) - 1)/xi; l2 = scale Gamma(1 - xi) a(2); t3 = 2 a(3)/a(2) - 3; l3 = t3 l2; a(c) = ln(c) exprel(xi ln c) = (c^xi - 1)/xi.

Steps: Check inputs (shape < 1). l1 from the mean term, l2 from exp(ln_gamma_1p(-xi)) a(2), t3 from the a(c) form, l3 = t3 l2; each field goes through the finite-value check.

Range and errors: loc, shape finite; scale > 0; shape < 1. Errors: InvalidInput, NoValue.

Derivation: Write b_r = E[x F(x)^r]. The expected value of the largest of r + 1 independent values is (r + 1) b_r, because the largest has the distribution function F^(r+1) and density (r + 1) F^r f. The L-moments are the following combinations of expected values of order statistics: l1 = b0, l2 = 2 b1 - b0, l3 = 6 b2 - 6 b1 + b0, l4 = 20 b3 - 30 b2 + 12 b1 - b0, with t3 = l3/l2 and t4 = l4/l2. For the GEV, F^r = exp(-r E) with E as in gev_mean, and x = loc + scale (E^(-xi) - 1)/xi. Then E[E^(-xi) exp(-r E)] is the integral of e^(-xi) exp(-(r + 1) e) de, which is Gamma(1 - xi)(r + 1)^(xi - 1). So (r + 1) b_r = loc + scale (Gamma(1 - xi)(r + 1)^xi - 1)/xi, defined for xi < 1. Put a(c) = (c^xi - 1)/xi = ln(c) exprel(xi ln c). Then l1 = b0 = loc + scale (Gamma(1 - xi) - 1)/xi. The combination 2 b1 - b0 is (2 b1 * 2 - 2 b0)/2 = ((loc + scale (Gamma 2^xi - 1)/xi) - (loc + scale (Gamma - 1)/xi)) = scale Gamma(1 - xi)(2^xi - 1)/xi = scale Gamma(1 - xi) a(2), as the code computes. For l3, write l3 = 2 (3 b2) - 3 (2 b1) + b0. The weights 2, -3, 1 on (r + 1) b_r sum to zero, so loc and the term -1 cancel and l3 = scale Gamma(1 - xi)(2 * 3^xi - 3 * 2^xi + 1)/xi. Using 2 * 3^xi - 3 * 2^xi + 1 = 2 (3^xi - 1) - 3 (2^xi - 1), the ratio l3/l2 = t3 = 2 (3^xi - 1)/(2^xi - 1) - 3 = 2 a(3)/a(2) - 3, and l3 = t3 l2. The code evaluates l1, l2, t3 in this form and sets l3 = t3 l2; at xi = 0 the limits are a(c) = ln c, giving the Gumbel values.

## gpd_l_moments

What it calculates: The L-moments l1, l2, l3 and the L-skewness t3 of a GPD curve.

Equation: l1 = loc + scale/(1 - xi); l2 = scale/((1 - xi)(2 - xi)); t3 = (1 + xi)/(3 - xi); l3 = t3 l2.

Steps: Check inputs (shape < 1); evaluate; each field goes through the finite-value check.

Range and errors: shape < 1; scale > 0. Errors: InvalidInput, NoValue.

Derivation: Write b_r = E[x F(x)^r]. The expected value of the largest of r + 1 independent values is (r + 1) b_r, because the largest has the distribution function F^(r+1) and density (r + 1) F^r f. The L-moments are the following combinations of expected values of order statistics: l1 = b0, l2 = 2 b1 - b0, l3 = 6 b2 - 6 b1 + b0, l4 = 20 b3 - 30 b2 + 12 b1 - b0, with t3 = l3/l2 and t4 = l4/l2. For the GPD, 1 - F = U is uniform on (0, 1) and x = loc + scale (U^(-xi) - 1)/xi. With a_r = E[x U^r] = loc/(r + 1) + (scale/xi)(1/(r + 1 - xi) - 1/(r + 1)) = loc/(r + 1) + scale/((r + 1)(r + 1 - xi)), the L-moments in terms of a_r are l1 = a0, l2 = a0 - 2 a1, l3 = a0 - 6 a1 + 6 a2, l4 = a0 - 12 a1 + 30 a2 - 20 a3 (the same polynomials in F replaced by 1 - F). Then l1 = loc + scale/(1 - xi); l2 = scale (1/(1 - xi) - 1/(2 - xi)) = scale/((1 - xi)(2 - xi)); l3 = scale (1/(1 - xi) - 3/(2 - xi) + 2/(3 - xi)), and the sum over common denominators gives l3 = scale (1 + xi)/((1 - xi)(2 - xi)(3 - xi)), so t3 = (1 + xi)/(3 - xi) and l3 = t3 l2, as in the code. The shape must be below 1 (NoValue otherwise); loc only moves l1.

## gev_l_kurtosis

What it calculates: The L-kurtosis of a GEV curve (a function of shape alone).

Equation: t4 = l4/l2, with the numerator expanded in a(c) = ln(c) exprel(xi ln c) for |shape| <= 1.

Steps: Check shape (finite, < 1). For |shape| <= 1 expand each a(c) as a series before subtracting (omitted terms after degree 23 are below 3e-21 in the ratio); else the closed form.

Range and errors: shape finite and < 1. Errors: InvalidInput, NoValue.

Derivation: Write b_r = E[x F(x)^r]. The expected value of the largest of r + 1 independent values is (r + 1) b_r, because the largest has the distribution function F^(r+1) and density (r + 1) F^r f. The L-moments are the following combinations of expected values of order statistics: l1 = b0, l2 = 2 b1 - b0, l3 = 6 b2 - 6 b1 + b0, l4 = 20 b3 - 30 b2 + 12 b1 - b0, with t3 = l3/l2 and t4 = l4/l2. For the GEV, F^r = exp(-r E) with E as in gev_mean, and x = loc + scale (E^(-xi) - 1)/xi. Then E[E^(-xi) exp(-r E)] is the integral of e^(-xi) exp(-(r + 1) e) de, which is Gamma(1 - xi)(r + 1)^(xi - 1). So (r + 1) b_r = loc + scale (Gamma(1 - xi)(r + 1)^xi - 1)/xi, defined for xi < 1. With l4 = 20 b3 - 30 b2 + 12 b1 - b0 = 5 (4 b3) - 10 (3 b2) + 6 (2 b1) - b0, the weights 5, -10, 6, -1 on (r + 1) b_r sum to zero, so loc and -1 cancel: l4 = scale Gamma(1 - xi)(5 (4^xi - 1) - 10 (3^xi - 1) + 6 (2^xi - 1))/xi. Dividing by l2 = scale Gamma(1 - xi)(2^xi - 1)/xi gives t4 = (5 (4^xi - 1) - 10 (3^xi - 1) + 6 (2^xi - 1))/(2^xi - 1), which does not depend on loc or scale. The code writes it with a(c) = (c^xi - 1)/xi, t4 = (5 a(4) - 10 a(3) + 6 a(2))/a(2), and expands each a(c) as a series in xi ln c for |xi| <= 1 before the subtraction, because the difference loses digits near xi = 0; the limit xi = 0 is the Gumbel value (5 ln 4 - 10 ln 3 + 6 ln 2)/ln 2 from a(c) = ln c.

## gpd_l_kurtosis

What it calculates: The L-kurtosis of a GPD curve (a function of shape alone).

Equation: t4 as a function of shape; see src/lmoments.rs.

Steps: Check shape; evaluate the closed form of the code.

Range and errors: shape finite and < 1. Errors: InvalidInput, NoValue.

Derivation: Write b_r = E[x F(x)^r]. The expected value of the largest of r + 1 independent values is (r + 1) b_r, because the largest has the distribution function F^(r+1) and density (r + 1) F^r f. The L-moments are the following combinations of expected values of order statistics: l1 = b0, l2 = 2 b1 - b0, l3 = 6 b2 - 6 b1 + b0, l4 = 20 b3 - 30 b2 + 12 b1 - b0, with t3 = l3/l2 and t4 = l4/l2. For the GPD, 1 - F = U is uniform and a_r = E[x U^r] = loc/(r + 1) + scale/((r + 1)(r + 1 - xi)), as in gpd_l_moments, with l4 = a0 - 12 a1 + 30 a2 - 20 a3. The loc terms cancel (1 - 6 + 10 - 5 = 0 is the sum for the weights over r + 1), leaving l4 = scale (1/(1 - xi) - 6/(2 - xi) + 10/(3 - xi) - 5/(4 - xi)). Over the common denominator (1 - xi)(2 - xi)(3 - xi)(4 - xi) the numerator is (1 + xi)(2 + xi) scale, so l4 = scale (1 + xi)(2 + xi)/((1 - xi)(2 - xi)(3 - xi)(4 - xi)). Dividing by l2 = scale/((1 - xi)(2 - xi)) gives t4 = (1 + xi)(2 + xi)/((3 - xi)(4 - xi)), the closed form of the code. The shape must be below 1.
