package sampling

func checkMultivariate[T Float](mean, lower, out []T) error {
	n := len(mean)
	if n == 0 {
		return &InvalidInputError{Name: "mean", Reason: "must be not empty and finite"}
	}
	for _, m := range mean {
		if !isFinite(m) {
			return &InvalidInputError{Name: "mean", Reason: "must be not empty and finite"}
		}
	}
	bad := n > int(^uint(0)>>1)/n || len(lower) != n*n
	for _, l := range lower {
		bad = bad || !isFinite(l)
	}
	if !bad {
		for i := 0; i < n; i++ {
			bad = bad || !(lower[i*n+i] > 0)
		}
	}
	if bad {
		return &InvalidInputError{Name: "lower", Reason: "must be n * n finite entries with a diagonal above 0"}
	}
	if len(out) != n {
		return &InvalidInputError{Name: "out", Reason: "must have the length of mean"}
	}
	return nil
}

// MultivariateNormal writes mean+L*z in mean units, drawing independent standard
// normals in forward order and transforming backwards. InvalidInputError checks
// mean, lower (finite n*n entries and positive diagonal), then out length.
// NoValueError reports a nonfinite result; NoConvergenceError propagates rejection.
func MultivariateNormal[T Float](mean, lower, out []T, rng RandomSource) error {
	if err := checkMultivariate(mean, lower, out); err != nil {
		return err
	}
	for i := range out {
		z, err := StandardNormal[T](rng)
		if err != nil {
			return err
		}
		out[i] = z
	}
	n := len(mean)
	for i := n - 1; i >= 0; i-- {
		acc := T(0)
		for j := 0; j <= i; j++ {
			acc += T(lower[i*n+j] * out[j])
		}
		y := mean[i] + acc
		if !isFinite(y) {
			return &NoValueError{Reason: "multivariate_normal result is not finite"}
		}
		out[i] = y
	}
	return nil
}

// UnitSphere writes dimensionless z/sqrt(sum(z²)), a uniform sphere point.
// The squared norm uses compensated summation. InvalidInputError names out for
// lengths outside [1,2^32-1]; NoConvergenceError reports rejected normals or zero norms.
func UnitSphere[T Float](out []T, rng RandomSource) error {
	if len(out) == 0 || uint64(len(out)) > 0xffffffff {
		return &InvalidInputError{Name: "out", Reason: "length must be from 1 through u32::MAX"}
	}
	for range RoundLimit {
		sum, correction := T(0), T(0)
		for i := range out {
			v, err := StandardNormal[T](rng)
			if err != nil {
				return err
			}
			out[i] = v
			y := T(v*v) - correction
			t := sum + y
			correction = (t - sum) - y
			sum = t
		}
		radius := sqrt(sum)
		if radius > 0 {
			for i := range out {
				out[i] /= radius
			}
			return nil
		}
	}
	return &NoConvergenceError{Reason: "unit_sphere drew only zero norms"}
}

// UnitBall writes a dimensionless uniform ball point, UnitSphere*exp(ln(u)/d).
// InvalidInputError names out for unsupported length; NoConvergenceError propagates
// sphere rejection. The radius uses one UniformOpen word after the direction.
func UnitBall[T Float](out []T, rng RandomSource) error {
	if uint64(len(out)) > 0xffffffff {
		return &InvalidInputError{Name: "out", Reason: "length exceeds u32::MAX"}
	}
	if err := UnitSphere(out, rng); err != nil {
		return err
	}
	radius := exp(ln(UniformOpen[T](rng.NextU64())) / T(len(out)))
	for i := range out {
		out[i] *= radius
	}
	return nil
}
