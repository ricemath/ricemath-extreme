# Methods of src/lmoments

## gev_l_moments

What it calculates: The L-moments l1, l2, l3 and the L-skewness t3 of a GEV curve.

Equation: l1 = loc + scale (Gamma(1 - xi) - 1)/xi; l2 = scale Gamma(1 - xi) a(2); t3 = 2 a(3)/a(2) - 3; l3 = t3 l2; a(c) = ln(c) exprel(xi ln c) = (c^xi - 1)/xi.

Steps: Check inputs (shape < 1). l1 from the mean term, l2 from exp(ln_gamma_1p(-xi)) a(2), t3 from the a(c) form, l3 = t3 l2; each field goes through the finite-value check.

Range and errors: loc, shape finite; scale > 0; shape < 1. Errors: InvalidInput, NoValue.

Source: Hosking (1990) is named by the spec and not read. The form with a(c) is a rewrite of the textbook form for small xi; no derivation is written here.

## gpd_l_moments

What it calculates: The L-moments l1, l2, l3 and the L-skewness t3 of a GPD curve.

Equation: l1 = loc + scale/(1 - xi); l2 = scale/((1 - xi)(2 - xi)); t3 = (1 + xi)/(3 - xi); l3 = t3 l2.

Steps: Check inputs (shape < 1); evaluate; each field goes through the finite-value check.

Range and errors: shape < 1; scale > 0. Errors: InvalidInput, NoValue.

Source: Hosking (1990) is named by the spec and not read; no derivation is written here.

## gev_l_kurtosis

What it calculates: The L-kurtosis of a GEV curve (a function of shape alone).

Equation: t4 = l4/l2, with the numerator expanded in a(c) = ln(c) exprel(xi ln c) for |shape| <= 1.

Steps: Check shape (finite, < 1). For |shape| <= 1 expand each a(c) as a series before subtracting (omitted terms after degree 23 are below 3e-21 in the ratio); else the closed form.

Range and errors: shape finite and < 1. Errors: InvalidInput, NoValue.

Source: not traced; the closed form is not written in this section, so the function stays a gap.

## gpd_l_kurtosis

What it calculates: The L-kurtosis of a GPD curve (a function of shape alone).

Equation: t4 as a function of shape; see src/lmoments.rs.

Steps: Check shape; evaluate the closed form of the code.

Range and errors: shape finite and < 1. Errors: InvalidInput, NoValue.

Source: not traced; no derivation is written here, so the function stays a gap.
