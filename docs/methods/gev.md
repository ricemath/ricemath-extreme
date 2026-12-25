# Methods of src/gev

## gev_pdf

What it calculates: The GEV density at x.

Equation: z = (x - loc) / scale; L = ln(1 + xi z) / xi = z log1p_ratio(xi z), and L = z at xi = 0; t = exp(-L). pdf = exp(-(1 + xi) L - t) / scale.

Steps: Check x, loc, scale, shape for finite values and scale > 0, in this order (InvalidInput). Compute z and L; outside the support the answer is the limit value of the table in the module header of src/gev.rs. Inside the support pdf = exp(-(1 + xi) L - t) / scale; outside it is 0.

Range and errors: x, loc, shape finite; scale finite and > 0; support 1 + xi z > 0. Unit of the result: 1 / unit of x. Errors: InvalidInput, NoValue for a nonfinite result.

Derivation: The cdf is F(z) = exp(-t) with t = (1 + xi z)^(-1/xi) = exp(-L). The density is dF/dx = (1/scale) dF/dz. With dt/dz = -(1 + xi z)^(-1/xi - 1) = -exp(-(1 + xi) L), the chain rule gives pdf = exp(-(1 + xi) L - t) / scale. The limit xi -> 0 is the Gumbel or exponential form, by L = z.

## gev_ln_pdf

What it calculates: The natural log of the GEV density at x.

Equation: z = (x - loc) / scale; L = ln(1 + xi z) / xi = z log1p_ratio(xi z), and L = z at xi = 0; t = exp(-L). ln_pdf = -ln(scale) - (1 + xi) L - t.

Steps: Check x, loc, scale, shape for finite values and scale > 0, in this order (InvalidInput). Compute z and L; outside the support the answer is the limit value of the table in the module header of src/gev.rs. Inside the support ln_pdf = -ln(scale) - (1 + xi) L - t; outside it NoValue.

Range and errors: Same inputs as gev_pdf. Outside the support: NoValue.

Derivation: Take the natural log of the density of gev_pdf: ln(1/scale) = -ln(scale), ln exp(-(1 + xi) L - t) = -(1 + xi) L - t.

## gev_cdf

What it calculates: The GEV cumulative probability at x.

Equation: z = (x - loc) / scale; L = ln(1 + xi z) / xi = z log1p_ratio(xi z), and L = z at xi = 0; t = exp(-L). cdf = exp(-t).

Steps: Check x, loc, scale, shape for finite values and scale > 0, in this order (InvalidInput). Compute z and L; outside the support the answer is the limit value of the table in the module header of src/gev.rs. Inside the support cdf as in the equation; below the support 0 or 1 by the sign of shape (module header).

Range and errors: Same inputs as gev_pdf. Result in [0, 1].

Definition: The GEV distribution function is F(x) = exp(-t) with t as above. The code writes it with L so that one formula covers every shape.

## gev_sf

What it calculates: The GEV survival probability 1 - cdf at x.

Equation: z = (x - loc) / scale; L = ln(1 + xi z) / xi = z log1p_ratio(xi z), and L = z at xi = 0; t = exp(-L). sf = 1 - exp(-t), computed as -exp_m1(-t).

Steps: Check x, loc, scale, shape for finite values and scale > 0, in this order (InvalidInput). Compute z and L; outside the support the answer is the limit value of the table in the module header of src/gev.rs. The code keeps the small tail accurate by exp_m1.

Range and errors: Same inputs as gev_pdf. Result in [0, 1].

Definition: The survival function is 1 - F(x), with F as in the cdf section.

## gev_quantile

What it calculates: The GEV value for a cumulative probability p.

Equation: quantile(p) = loc + scale w, y = -ln(p), w = -ln(y) exprel(-xi ln y).

Steps: Check p in [0, 1] and the parameters. p = 0 and p = 1 give the ends of the support (NoValue for an infinite end). Else compute y, then w with exprel (limit at xi = 0 is inside exprel), then loc + scale w.

Range and errors: p finite in [0, 1]; scale > 0. Errors: InvalidInput, NoValue at an infinite end.

Derivation: Set exp(-t) = p, so t = y = -ln p. Then (1 + xi z)^(-1/xi) = y, 1 + xi z = y^(-xi), z = (exp(-xi ln y) - 1)/xi = -ln(y) exprel(-xi ln y), with exprel(u) = (exp(u) - 1)/u.
