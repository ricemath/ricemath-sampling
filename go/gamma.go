package sampling

func positiveGamma[T Float](value T, name string) error {
	if !isFinite(value) || value <= 0 {
		return &InvalidInputError{Name: name, Reason: "must be finite and positive"}
	}
	return nil
}

func finiteGammaValue[T Float](value T, reason string) (T, error) {
	if !isFinite(value) {
		return 0, &NoValueError{Reason: reason}
	}
	return value, nil
}

func unitGamma[T Float](alpha T, rng RandomSource) (T, error) {
	if alpha < 1 {
		g, err := unitGamma(alpha+T(1), rng)
		if err != nil {
			return 0, err
		}
		lu := ln(UniformFine[T](rng))
		return g * exp(lu/alpha), nil
	}
	d := alpha - T(1)/T(3)
	c := T(1) / sqrt(T(9)*d)
	for range RoundLimit {
		z, err := StandardNormal[T](rng)
		if err != nil {
			return 0, err
		}
		w := T(1) + T(c*z)
		if w > 0 {
			v := T(w*w) * w
			u := UniformFine[T](rng)
			rhs := T(T(T(T(0.5)*z)*z)+d) - T(d*v) + T(d*ln(v))
			if ln(u) < rhs {
				return d * v, nil
			}
		}
	}
	return 0, &NoConvergenceError{Reason: "gamma rejected every round"}
}

// gammaPair validates both inputs before drawing either factor, in argument order.
func gammaPair[T Float](a, b T, names [2]string, rng RandomSource, first, second func(T, RandomSource) (T, error), combine func(T, T) T, reason string) (T, error) {
	for i, v := range [2]T{a, b} {
		if names[i] != "" {
			if err := positiveGamma(v, names[i]); err != nil {
				return 0, err
			}
		}
	}
	x, err := first(a, rng)
	if err != nil {
		return 0, err
	}
	y, err := second(b, rng)
	if err != nil {
		return 0, err
	}
	return finiteGammaValue(combine(x, y), reason)
}
func gammaScale[T Float](scale T, _ RandomSource) (T, error) { return scale, nil }
func halfGamma[T Float](a T, r RandomSource) (T, error)      { return unitGamma(T(0.5)*a, r) }

// Gamma returns scale*G(shape) in scale units; InvalidInputError checks positive finite shape then scale; NoValueError reports overflow; NoConvergenceError reports rejection.
func Gamma[T Float](shape, scale T, rng RandomSource) (T, error) {
	return gammaPair(shape, scale, [2]string{"shape", "scale"}, rng, unitGamma[T], gammaScale[T], func(x, y T) T { return y * x }, "gamma result is not finite")
}

// Beta returns dimensionless G(a)/(G(a)+G(b)); InvalidInputError checks positive finite a then b; NoValueError reports zero sum/overflow; NoConvergenceError reports rejection.
func Beta[T Float](a, b T, rng RandomSource) (T, error) {
	return gammaPair(a, b, [2]string{"a", "b"}, rng, unitGamma[T], unitGamma[T], func(x, y T) T { return x / (x + y) }, "beta result is not finite")
}

// ChiSquared returns dimensionless 2*G(degreesOfFreedom/2); InvalidInputError names degrees_of_freedom for nonpositive/nonfinite input; NoValueError reports overflow; NoConvergenceError reports rejection.
func ChiSquared[T Float](degreesOfFreedom T, rng RandomSource) (T, error) {
	return gammaPair(degreesOfFreedom, T(2), [2]string{"degrees_of_freedom", ""}, rng, halfGamma[T], gammaScale[T], func(x, y T) T { return y * x }, "chi_squared result is not finite")
}

// StudentT returns dimensionless z/sqrt(2*G(nu/2)/nu), drawing z first; InvalidInputError names degrees_of_freedom for nonpositive/nonfinite input; NoValueError reports overflow; NoConvergenceError reports rejection.
func StudentT[T Float](degreesOfFreedom T, rng RandomSource) (T, error) {
	return gammaPair(degreesOfFreedom, degreesOfFreedom, [2]string{"degrees_of_freedom", ""}, rng, func(_ T, r RandomSource) (T, error) { return StandardNormal[T](r) }, halfGamma[T], func(x, y T) T { return x / sqrt(T(T(2)*y)/degreesOfFreedom) }, "student_t result is not finite")
}

// FisherF returns dimensionless (ChiSquared(d1)/d1)/(ChiSquared(d2)/d2); InvalidInputError checks positive finite d1 then d2; NoValueError reports overflow; NoConvergenceError reports rejection.
func FisherF[T Float](d1, d2 T, rng RandomSource) (T, error) {
	return gammaPair(d1, d2, [2]string{"d1", "d2"}, rng, ChiSquared[T], ChiSquared[T], func(x, y T) T { return (x / d1) / (y / d2) }, "fisher_f result is not finite")
}

// Dirichlet writes dimensionless gamma(alpha[i],1) draws divided by their sum. InvalidInputError checks nonempty positive finite alpha then out length. NoValueError reports a zero/nonfinite sum; NoConvergenceError propagates rejection.
func Dirichlet[T Float](alpha, out []T, rng RandomSource) error {
	if len(alpha) == 0 {
		return &InvalidInputError{Name: "alpha", Reason: "must not be empty"}
	}
	for _, a := range alpha {
		if err := positiveGamma(a, "alpha"); err != nil {
			return err
		}
	}
	if len(out) != len(alpha) {
		return &InvalidInputError{Name: "out", Reason: "must have the length of alpha"}
	}
	sum := T(0)
	for i, a := range alpha {
		g, err := Gamma(a, T(1), rng)
		if err != nil {
			return err
		}
		out[i] = g
		sum += g
	}
	if sum == 0 || !isFinite(sum) {
		return &NoValueError{Reason: "dirichlet sum is zero or not finite"}
	}
	for i := range out {
		out[i] /= sum
	}
	return nil
}
