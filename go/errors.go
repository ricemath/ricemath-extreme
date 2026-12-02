package extreme

import "errors"

// Error categories for errors.Is, including through wrapped errors.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrNoValue       = errors.New("no value")
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError identifies the first invalid argument and its cause.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes valid inputs for which no finite value exists.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError describes an iteration that exhausted its step limit.
type NoConvergenceError struct{ Reason string }

func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is ErrNoConvergence.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
