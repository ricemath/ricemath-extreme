# Methods of src/gpd

## gpd_pdf

What it calculates: The GPD density at x.

Equation: z = (x - loc) / scale; L = ln(1 + xi z) / xi = z log1p_ratio(xi z), and L = z at xi = 0. pdf = exp(-(1 + xi) L) / scale.

Steps: Check x, loc, scale, shape for finite values and scale > 0, in this order (InvalidInput). Compute z and L; outside the support the answer is the limit value of the table in the module header of src/gpd.rs. Inside the support pdf = exp(-(1 + xi) L) / scale; outside it is 0.

Range and errors: x, loc, shape finite; scale finite and > 0; support z >= 0 and 1 + xi z > 0. Unit of the result: 1 / unit of x. Errors: InvalidInput, NoValue for a nonfinite result.

Derivation: The cdf is F(z) = 1 - exp(-L) with (1 + xi z)^(-1/xi) = exp(-L). The density is dF/dx = (1/scale) dF/dz. With dt/dz = -(1 + xi z)^(-1/xi - 1) = -exp(-(1 + xi) L), the chain rule gives pdf = exp(-(1 + xi) L) / scale. The limit xi -> 0 is the Gumbel or exponential form, by L = z.

## gpd_ln_pdf

What it calculates: The natural log of the GPD density at x.

Equation: z = (x - loc) / scale; L = ln(1 + xi z) / xi = z log1p_ratio(xi z), and L = z at xi = 0. ln_pdf = -ln(scale) - (1 + xi) L.

Steps: Check x, loc, scale, shape for finite values and scale > 0, in this order (InvalidInput). Compute z and L; outside the support the answer is the limit value of the table in the module header of src/gpd.rs. Inside the support ln_pdf = -ln(scale) - (1 + xi) L; outside it NoValue.

Range and errors: Same inputs as gpd_pdf. Outside the support: NoValue.

Derivation: Take the natural log of the density of gpd_pdf: ln(1/scale) = -ln(scale), ln exp(-(1 + xi) L) = -(1 + xi) L.

## gpd_cdf

What it calculates: The GPD cumulative probability at x.

Equation: z = (x - loc) / scale; L = ln(1 + xi z) / xi = z log1p_ratio(xi z), and L = z at xi = 0. cdf = 1 - exp(-L), computed as -exp_m1(-L).

Steps: Check x, loc, scale, shape for finite values and scale > 0, in this order (InvalidInput). Compute z and L; outside the support the answer is the limit value of the table in the module header of src/gpd.rs. Inside the support cdf as in the equation; below the support 0 or 1 by the sign of shape (module header).

Range and errors: Same inputs as gpd_pdf. Result in [0, 1].

Definition: The GPD distribution function is F(x) = 1 - exp(-L) with L as above. The code writes it with L so that one formula covers every shape.

## gpd_sf

What it calculates: The GPD survival probability 1 - cdf at x.

Equation: z = (x - loc) / scale; L = ln(1 + xi z) / xi = z log1p_ratio(xi z), and L = z at xi = 0. sf = exp(-L).

Steps: Check x, loc, scale, shape for finite values and scale > 0, in this order (InvalidInput). Compute z and L; outside the support the answer is the limit value of the table in the module header of src/gpd.rs. The code keeps the small tail accurate by exp_m1.

Range and errors: Same inputs as gpd_pdf. Result in [0, 1].

Definition: The survival function is 1 - F(x), with F as in the cdf section.

## gpd_quantile

What it calculates: The GPD value for a cumulative probability p.

Equation: quantile(p) = loc + scale w, y = -ln_1p(-p), w = y exprel(xi y).

Steps: Check p in [0, 1] and the parameters. p = 0 and p = 1 give the ends of the support (NoValue for an infinite end). Else compute y, then w with exprel (limit at xi = 0 is inside exprel), then loc + scale w.

Range and errors: p finite in [0, 1]; scale > 0. Errors: InvalidInput, NoValue at an infinite end.

Derivation: Set 1 - (1 + xi z)^(-1/xi) = p, so ln(1 + xi z)/xi = -ln(1 - p) = y. Then 1 + xi z = exp(xi y) and z = (exp(xi y) - 1)/xi = y exprel(xi y).
