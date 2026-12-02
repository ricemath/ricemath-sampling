package sampling

import "math"

func inversionPositive[T Float](value T, name string) error {
	if !isFinite(value) || value <= 0 {
		return &InvalidInputError{Name: name, Reason: "must be finite and positive"}
	}
	return nil
}

func inversionLocationScale[T Float](location, scale T) error {
	if !isFinite(location) {
		return &InvalidInputError{Name: "location", Reason: "must be finite"}
	}
	return inversionPositive(scale, "scale")
}

func inversionTail[T Float](rng RandomSource) (bool, T) {
	upper := rng.NextU64()>>63 != 0
	return upper, T(0.5) * UniformFine[T](rng)
}

func inversionEnergy[T Float](upper bool, p T) T {
	if upper {
		return -ln(p)
	}
	return -ln1p(-p)
}

func inversionFinite[T Float](value T) (T, error) {
	if !isFinite(value) {
		return 0, &NoValueError{Reason: "inversion result is not finite"}
	}
	return value, nil
}

// Exponential returns e/rate, e=-ln1p(-p) or -ln(p), in inverse rate units.
// Rate must be finite and positive (InvalidInputError named rate); a nonfinite
// result gives NoValueError. Unit-rate tails reach about 709.1 (float64), 88 (float32).
func Exponential[T Float](rate T, rng RandomSource) (T, error) {
	if err := inversionPositive(rate, "rate"); err != nil {
		return 0, err
	}
	upper, p := inversionTail[T](rng)
	return inversionFinite(inversionEnergy(upper, p) / rate)
}

// Weibull returns scale*e^(1/shape), with exponential energy e, in scale units.
// Shape and scale must be finite and positive, checked in order (InvalidInputError).
// Nonfinite results give NoValueError; tail p reaches 2^-1023 or 2^-127.
func Weibull[T Float](shape, scale T, rng RandomSource) (T, error) {
	if err := inversionPositive(shape, "shape"); err != nil {
		return 0, err
	}
	if err := inversionPositive(scale, "scale"); err != nil {
		return 0, err
	}
	upper, p := inversionTail[T](rng)
	return inversionFinite(scale * powf(inversionEnergy(upper, p), T(1)/shape))
}

// Gumbel returns location-scale*ln(g), with opposite-tail energy g, in location units.
// Location must be finite and scale finite and positive, checked in order
// (InvalidInputError). Nonfinite results give NoValueError; p reaches 2^-1023 or 2^-127.
func Gumbel[T Float](location, scale T, rng RandomSource) (T, error) {
	if err := inversionLocationScale(location, scale); err != nil {
		return 0, err
	}
	upper, p := inversionTail[T](rng)
	return inversionFinite(location - T(scale*ln(inversionEnergy(!upper, p))))
}

// Logistic returns location +/- scale*(ln(p)-ln1p(-p)), in location units.
// Location must be finite and scale finite and positive, checked in order
// (InvalidInputError). Nonfinite results give NoValueError; unit tails reach 709.1 or 88.
func Logistic[T Float](location, scale T, rng RandomSource) (T, error) {
	if err := inversionLocationScale(location, scale); err != nil {
		return 0, err
	}
	upper, p := inversionTail[T](rng)
	d := ln(p) - ln1p(-p)
	if upper {
		return inversionFinite(location - T(scale*d))
	}
	return inversionFinite(location + T(scale*d))
}

// Cauchy returns location +/- scale/tan(PI*p), in location units.
// Location must be finite and scale finite and positive, checked in order
// (InvalidInputError). Nonfinite results give NoValueError; p reaches 2^-1023 or 2^-127.
func Cauchy[T Float](location, scale T, rng RandomSource) (T, error) {
	if err := inversionLocationScale(location, scale); err != nil {
		return 0, err
	}
	upper, p := inversionTail[T](rng)
	c := scale / tan(T(math.Pi)*p)
	if upper {
		return inversionFinite(location + c)
	}
	return inversionFinite(location - c)
}

// Pareto returns scale*exp(e/shape), with exponential energy e, in scale units.
// Shape and scale must be finite and positive, checked in order (InvalidInputError).
// Nonfinite results give NoValueError; tail p reaches 2^-1023 or 2^-127.
func Pareto[T Float](shape, scale T, rng RandomSource) (T, error) {
	if err := inversionPositive(shape, "shape"); err != nil {
		return 0, err
	}
	if err := inversionPositive(scale, "scale"); err != nil {
		return 0, err
	}
	upper, p := inversionTail[T](rng)
	return inversionFinite(scale * exp(inversionEnergy(upper, p)/shape))
}
