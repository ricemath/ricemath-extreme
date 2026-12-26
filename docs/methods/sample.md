# Methods of src/sample

## sample_l_moments

What it calculates: The sample L-moments l1, l2, l3 and t3 of sorted data.

Equation: b0 = (1/n) sum x_i; b1 = (1/n) sum i/(n-1) x_i; b2 = (1/n) sum i(i-1)/((n-1)(n-2)) x_i; l1 = b0, l2 = 2 b1 - b0, l3 = 6 b2 - 6 b1 + b0, t3 = l3/l2 (i from 0).

Steps: Check data: at least 3 finite values, sorted ascending (InvalidInput). Build for each index the integer weights of l1, l2, l3 over the common denominators and sum w_i x_i in data order. l2 = 0 gives NoValue.

Range and errors: n >= 3, sorted. Float counters are exact below 2^24 in f32. Errors: InvalidInput, NoValue.

Derivation: For a sample of n values sorted ascending, x_(0) <= ... <= x_(n-1), the estimate of b_r = E[x F^r] with no bias is the mean over the sample of x times the probability that the value is the largest of r + 1 values drawn without replacement from the sample. For the value of index i (from 0), the other r values must come from the i values below it: the probability is C(i, r)/C(n - 1, r). So b_r = (1/n) sum_i C(i, r)/C(n - 1, r) x_(i), with weights 1 for r = 0, i/(n - 1) for r = 1 and i (i - 1)/((n - 1)(n - 2)) for r = 2. Each is unbiased: the expected value of the largest of r + 1 distinct draws from n iid values is (r + 1) b_r, which is the population quantity of the L-moment derivation in gev_l_moments. The code then forms l1 = b0, l2 = 2 b1 - b0, l3 = 6 b2 - 6 b1 + b0 and t3 = l3/l2, with integer weights over a common denominator, and returns NoValue when l2 = 0 (all values equal). It needs at least three sorted finite values.
