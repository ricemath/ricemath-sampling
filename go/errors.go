package sampling

import "errors"

// Error sentinels identify the corresponding Rust error variants with errors.Is.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrNoValue       = errors.New("no value")
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError identifies an invalid argument and the reason it was rejected.
type InvalidInputError struct{ Name, Reason string }

// Error returns the Rust Display text.
func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError reports why a sample has no finite value.
type NoValueError struct{ Reason string }

// Error returns the Rust Display text.
func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError reports why an iteration reached its round limit.
type NoConvergenceError struct{ Reason string }

// Error returns the Rust Display text.
func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is ErrNoConvergence.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
