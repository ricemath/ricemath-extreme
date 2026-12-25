# Methods of src/return_level

## gev_return_level

What it calculates: The GEV level that a block maximum passes with probability 1/period.

Equation: y = -ln_1p(-1/period); ly = ln(y); level = loc + scale (-ly) exprel(-xi ly).

Steps: Check period > 1 and parameters; compute y, ly; evaluate.

Range and errors: period finite > 1. Errors: InvalidInput, NoValue.

Source: not traced; it is the quantile at 1 - 1/period. The gap stays.

## gpd_return_level

What it calculates: The GPD level that one of period observations passes on average.

Equation: m = period rate; lm = ln(m); level = threshold + scale lm exprel(xi lm).

Steps: Check period > 0, 0 < rate <= 1, threshold, scale, shape; m < 1 gives NoValue; evaluate.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced. The gap stays.

## gev_return_level_gradient

What it calculates: The gradient of the GEV return level in (loc, scale, shape).

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; the delta method is not derived here, so the function stays a gap.

## gev_return_level_variance

What it calculates: The delta-method variance g' cov g of the GEV return level.

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; the delta method is not derived here, so the function stays a gap.

## gpd_return_level_gradient

What it calculates: The gradient of the GPD return level in (rate, scale, shape).

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; the delta method is not derived here, so the function stays a gap.

## gpd_return_level_variance

What it calculates: The delta-method variance g' cov g of the GPD return level.

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; the delta method is not derived here, so the function stays a gap.

## gev_return_period

What it calculates: The period of a GEV level (the inverse of gev_return_level).

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; the delta method is not derived here, so the function stays a gap.

## gpd_return_period

What it calculates: The period of a GPD level (the inverse of gpd_return_level).

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; the delta method is not derived here, so the function stays a gap.

## gev_return_level_interval

What it calculates: The interval level +/- z sqrt(variance) of the GEV return level.

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; the delta method is not derived here, so the function stays a gap.

## gpd_return_level_interval

What it calculates: The interval level +/- z sqrt(variance) of the GPD return level.

Equation: See the rustdoc of the function and the module header of src/return_level.rs.

Steps: Check the inputs, then evaluate as the rustdoc says; the interval and variance functions call the gradient and the level functions.

Range and errors: Errors: InvalidInput, NoValue.

Source: not traced; the delta method is not derived here, so the function stays a gap.
