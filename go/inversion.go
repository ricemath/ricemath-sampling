package sampling

import "math"

// inversion draws the side bit, then p=UniformFine/2, after ordered input checks.
func inversion[T Float](kind, name string, a, scale T, rng RandomSource) (T, error) {
	if !isFinite(a) || (name != "location" && a <= 0) {
		return 0, &InvalidInputError{Name: name, Reason: choose(name == "location", "must be finite", "must be finite and positive")}
	}
	if kind != "exponential" && (!isFinite(scale) || scale <= 0) {
		return 0, &InvalidInputError{Name: "scale", Reason: "must be finite and positive"}
	}
	upper := rng.NextU64()>>63 != 0
	p := T(0.5) * UniformFine[T](rng)
	var value T
	switch kind {
	case "exponential":
		value = inversionEnergy(upper, p) / a
	case "weibull":
		value = scale * powf(inversionEnergy(upper, p), T(1)/a)
	case "pareto":
		value = scale * exp(inversionEnergy(upper, p)/a)
	case "gumbel":
		value = a - T(scale*ln(inversionEnergy(!upper, p)))
	case "logistic":
		d := T(scale * T(ln(p)-ln1p(-p)))
		value = choose(upper, a-d, a+d)
	case "cauchy":
		d := scale / tan(T(math.Pi)*p)
		value = choose(upper, a+d, a-d)
	}
	if !isFinite(value) {
		return 0, &NoValueError{Reason: "inversion result is not finite"}
	}
	return value, nil
}

func inversionEnergy[T Float](upper bool, p T) T {
	if upper {
		return -ln(p)
	}
	return -ln1p(-p)
}

// Exponential returns -ln(U)/rate in inverse rate units; InvalidInputError: nonpositive/nonfinite rate; NoValueError: overflow.
func Exponential[T Float](rate T, rng RandomSource) (T, error) {
	return inversion("exponential", "rate", rate, T(1), rng)
}

// Weibull returns scale*(-ln(U))^(1/shape) in scale units; InvalidInputError: nonpositive/nonfinite shape or scale; NoValueError: overflow.
func Weibull[T Float](shape, scale T, rng RandomSource) (T, error) {
	return inversion("weibull", "shape", shape, scale, rng)
}

// Gumbel returns location-scale*ln(-ln(U)) in location units; InvalidInputError: nonfinite location or nonpositive/nonfinite scale; NoValueError: overflow.
func Gumbel[T Float](location, scale T, rng RandomSource) (T, error) {
	return inversion("gumbel", "location", location, scale, rng)
}

// Logistic returns location+scale*ln(U/(1-U)) in location units; InvalidInputError: nonfinite location or nonpositive/nonfinite scale; NoValueError: overflow.
func Logistic[T Float](location, scale T, rng RandomSource) (T, error) {
	return inversion("logistic", "location", location, scale, rng)
}

// Cauchy returns location+scale*tan(PI*(U-1/2)) in location units; InvalidInputError: nonfinite location or nonpositive/nonfinite scale; NoValueError: overflow.
func Cauchy[T Float](location, scale T, rng RandomSource) (T, error) {
	return inversion("cauchy", "location", location, scale, rng)
}

// Pareto returns scale*U^(-1/shape) in scale units; InvalidInputError: nonpositive/nonfinite shape or scale; NoValueError: overflow.
func Pareto[T Float](shape, scale T, rng RandomSource) (T, error) {
	return inversion("pareto", "shape", shape, scale, rng)
}
