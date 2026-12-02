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
		if upper {
			value = a - d
		} else {
			value = a + d
		}
	case "cauchy":
		d := scale / tan(T(math.Pi)*p)
		if upper {
			value = a + d
		} else {
			value = a - d
		}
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

// Exponential returns e/rate in inverse rate units, e=-ln(p) or -ln1p(-p).
// InvalidInputError rejects nonpositive/nonfinite rate; NoValueError rejects nonfinite results.
func Exponential[T Float](rate T, rng RandomSource) (T, error) {
	return inversion("exponential", "rate", rate, T(1), rng)
}

// Weibull returns scale*e^(1/shape) in scale units, e=-ln(p) or -ln1p(-p).
// InvalidInputError checks positive finite shape then scale; NoValueError rejects nonfinite results.
func Weibull[T Float](shape, scale T, rng RandomSource) (T, error) {
	return inversion("weibull", "shape", shape, scale, rng)
}

// Gumbel returns location-scale*ln(g) in location units, g the opposite-tail energy.
// InvalidInputError checks finite location then positive finite scale; NoValueError rejects nonfinite results.
func Gumbel[T Float](location, scale T, rng RandomSource) (T, error) {
	return inversion("gumbel", "location", location, scale, rng)
}

// Logistic returns location +/- scale*(ln(p)-ln1p(-p)) in location units.
// InvalidInputError checks finite location then positive finite scale; NoValueError rejects nonfinite results.
func Logistic[T Float](location, scale T, rng RandomSource) (T, error) {
	return inversion("logistic", "location", location, scale, rng)
}

// Cauchy returns location +/- scale/tan(PI*p) in location units.
// InvalidInputError checks finite location then positive finite scale; NoValueError rejects nonfinite results.
func Cauchy[T Float](location, scale T, rng RandomSource) (T, error) {
	return inversion("cauchy", "location", location, scale, rng)
}

// Pareto returns scale*exp(e/shape) in scale units, e=-ln(p) or -ln1p(-p).
// InvalidInputError checks positive finite shape then scale; NoValueError rejects nonfinite results.
func Pareto[T Float](shape, scale T, rng RandomSource) (T, error) {
	return inversion("pareto", "shape", shape, scale, rng)
}
