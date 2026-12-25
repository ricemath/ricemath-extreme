# Methods of src/uncertain

## Measured-new

What it calculates: Builds a value with a standard deviation.

Equation: No equation.

Steps: Check std_dev finite and at least 0 (BadStdDev); keep both numbers.

Range and errors: std_dev finite, >= 0. Error: UncertainError::BadStdDev.

Definition: A value with a standard deviation; std_dev = 0 is an exact input.

## Measured-exact

What it calculates: Builds an exact value (std_dev = 0).

Equation: No equation.

Steps: Keep the value with std_dev 0.

Range and errors: None.

Definition: An exact input has standard deviation 0.

## Measured-accessors

What it calculates: The plain accessors value and std_dev.

Equation: No equation.

Steps: Return the stored number.

Range and errors: None.

Definition: An accessor returns a stored number.
