# Methods of src/kernel

## batch_kernel

What it calculates: The name of the lane kernel in use: scalar, avx2 or neon.

Equation: No equation.

Steps: Read the kernel choice and return its name.

Range and errors: None.

Definition: A report of the kernel name; it computes nothing.

## force_scalar_kernel

What it calculates: Forces the scalar kernel (feature simd only).

Equation: No equation.

Steps: Set the switch of the simd module.

Range and errors: None.

Definition: A switch for tests; it computes nothing.
