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

// gammaFamily shares ordered validation and error propagation for scalar gamma laws.
func gammaFamily[T Float](kind, first, second string, a, b T, rng RandomSource) (T, error) {
	if err := positiveGamma(a, first); err != nil {
		return 0, err
	}
	if second != "" {
		if err := positiveGamma(b, second); err != nil {
			return 0, err
		}
	}
	var x T
	var err error
	switch kind {
	case "student_t":
		x, err = StandardNormal[T](rng)
	case "chi_squared":
		x, err = unitGamma(T(0.5)*a, rng)
	case "fisher_f":
		x, err = ChiSquared(a, rng)
	default:
		x, err = unitGamma(a, rng)
	}
	if err != nil {
		return 0, err
	}
	var y T
	switch kind {
	case "gamma":
		x = b * x
	case "chi_squared":
		x = T(2) * x
	case "beta":
		y, err = unitGamma(b, rng)
		if err == nil && (x+y == 0 || isNaN(x+y)) {
			return 0, &NoValueError{Reason: "beta sum is zero"}
		}
		x /= x + y
	case "student_t":
		y, err = unitGamma(T(0.5)*a, rng)
		x /= sqrt(T(T(2)*y) / a)
	case "fisher_f":
		y, err = ChiSquared(b, rng)
		x = (x / a) / (y / b)
	}
	if err != nil {
		return 0, err
	}
	return finiteGammaValue(x, kind+" result is not finite")
}

// Gamma returns scale*G(shape) in scale units; InvalidInputError checks positive finite shape then scale; NoValueError reports overflow; NoConvergenceError reports rejection.
func Gamma[T Float](shape, scale T, rng RandomSource) (T, error) {
	return gammaFamily("gamma", "shape", "scale", shape, scale, rng)
}

// Beta returns dimensionless G(a)/(G(a)+G(b)); InvalidInputError checks positive finite a then b; NoValueError reports zero sum/overflow; NoConvergenceError reports rejection.
func Beta[T Float](a, b T, rng RandomSource) (T, error) {
	return gammaFamily("beta", "a", "b", a, b, rng)
}

// ChiSquared returns dimensionless 2*G(degreesOfFreedom/2); InvalidInputError names degrees_of_freedom for nonpositive/nonfinite input; NoValueError reports overflow; NoConvergenceError reports rejection.
func ChiSquared[T Float](degreesOfFreedom T, rng RandomSource) (T, error) {
	return gammaFamily("chi_squared", "degrees_of_freedom", "", degreesOfFreedom, T(0), rng)
}

// StudentT returns dimensionless z/sqrt(2*G(nu/2)/nu), drawing z first; InvalidInputError names degrees_of_freedom for nonpositive/nonfinite input; NoValueError reports overflow; NoConvergenceError reports rejection.
func StudentT[T Float](degreesOfFreedom T, rng RandomSource) (T, error) {
	return gammaFamily("student_t", "degrees_of_freedom", "", degreesOfFreedom, T(0), rng)
}

// FisherF returns dimensionless (ChiSquared(d1)/d1)/(ChiSquared(d2)/d2); InvalidInputError checks positive finite d1 then d2; NoValueError reports overflow; NoConvergenceError reports rejection.
func FisherF[T Float](d1, d2 T, rng RandomSource) (T, error) {
	return gammaFamily("fisher_f", "d1", "d2", d1, d2, rng)
}

// Dirichlet writes dimensionless gamma(alpha[i],1) draws divided by their sum.
// InvalidInputError checks nonempty positive finite alpha then out length.
// NoValueError reports a zero/nonfinite sum; NoConvergenceError propagates rejection.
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
