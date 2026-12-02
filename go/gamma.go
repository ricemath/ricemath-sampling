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

// Gamma returns scale*g, g of shape shape by Marsaglia-Tsang rejection and a
// power transform below shape 1. The result has scale units. InvalidInputError
// checks positive finite shape then scale; NoValueError reports overflow and
// NoConvergenceError reports exhausted rejection.
func Gamma[T Float](shape, scale T, rng RandomSource) (T, error) {
	if err := positiveGamma(shape, "shape"); err != nil {
		return 0, err
	}
	if err := positiveGamma(scale, "scale"); err != nil {
		return 0, err
	}
	g, err := unitGamma(shape, rng)
	if err != nil {
		return 0, err
	}
	return finiteGammaValue(scale*g, "gamma result is not finite")
}

// Beta returns dimensionless x/(x+y), with independent unit gammas of shapes a,b.
// InvalidInputError checks positive finite a then b; NoValueError reports a zero
// sum or nonfinite result, and NoConvergenceError propagates rejection.
func Beta[T Float](a, b T, rng RandomSource) (T, error) {
	if err := positiveGamma(a, "a"); err != nil {
		return 0, err
	}
	if err := positiveGamma(b, "b"); err != nil {
		return 0, err
	}
	x, err := unitGamma(a, rng)
	if err != nil {
		return 0, err
	}
	y, err := unitGamma(b, rng)
	if err != nil {
		return 0, err
	}
	sum := x + y
	if sum == 0 || isNaN(sum) {
		return 0, &NoValueError{Reason: "beta sum is zero"}
	}
	return finiteGammaValue(x/sum, "beta result is not finite")
}

// ChiSquared returns dimensionless 2*Gamma(degreesOfFreedom/2,1).
// InvalidInputError names degrees_of_freedom for a nonpositive or nonfinite value;
// NoValueError reports overflow and NoConvergenceError propagates rejection.
func ChiSquared[T Float](degreesOfFreedom T, rng RandomSource) (T, error) {
	if err := positiveGamma(degreesOfFreedom, "degrees_of_freedom"); err != nil {
		return 0, err
	}
	g, err := unitGamma(T(0.5)*degreesOfFreedom, rng)
	if err != nil {
		return 0, err
	}
	return finiteGammaValue(T(2)*g, "chi_squared result is not finite")
}

// StudentT returns dimensionless z/sqrt(v/degreesOfFreedom), drawing z before
// chi-squared v. InvalidInputError names degrees_of_freedom for nonpositive or
// nonfinite input; NoValueError reports a nonfinite result; NoConvergenceError propagates.
func StudentT[T Float](degreesOfFreedom T, rng RandomSource) (T, error) {
	if err := positiveGamma(degreesOfFreedom, "degrees_of_freedom"); err != nil {
		return 0, err
	}
	z, err := StandardNormal[T](rng)
	if err != nil {
		return 0, err
	}
	g, err := unitGamma(T(0.5)*degreesOfFreedom, rng)
	if err != nil {
		return 0, err
	}
	v := T(2) * g
	return finiteGammaValue(z/sqrt(v/degreesOfFreedom), "student_t result is not finite")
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

// FisherF returns dimensionless (ChiSquared(d1)/d1)/(ChiSquared(d2)/d2).
// InvalidInputError checks positive finite d1 then d2; NoValueError reports a
// nonfinite result; NoConvergenceError propagates rejection.
func FisherF[T Float](d1, d2 T, rng RandomSource) (T, error) {
	if err := positiveGamma(d1, "d1"); err != nil {
		return 0, err
	}
	if err := positiveGamma(d2, "d2"); err != nil {
		return 0, err
	}
	x, err := ChiSquared(d1, rng)
	if err != nil {
		return 0, err
	}
	y, err := ChiSquared(d2, rng)
	if err != nil {
		return 0, err
	}
	return finiteGammaValue((x/d1)/(y/d2), "fisher_f result is not finite")
}
