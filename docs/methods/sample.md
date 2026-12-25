# Methods of src/sample

## sample_l_moments

What it calculates: The sample L-moments l1, l2, l3 and t3 of sorted data.

Equation: b0 = (1/n) sum x_i; b1 = (1/n) sum i/(n-1) x_i; b2 = (1/n) sum i(i-1)/((n-1)(n-2)) x_i; l1 = b0, l2 = 2 b1 - b0, l3 = 6 b2 - 6 b1 + b0, t3 = l3/l2 (i from 0).

Steps: Check data: at least 3 finite values, sorted ascending (InvalidInput). Build for each index the integer weights of l1, l2, l3 over the common denominators and sum w_i x_i in data order. l2 = 0 gives NoValue.

Range and errors: n >= 3, sorted. Float counters are exact below 2^24 in f32. Errors: InvalidInput, NoValue.

Source: Hosking (1990) is named by the spec and not read. The unbiased weights are not derived here, so the function stays a gap.
