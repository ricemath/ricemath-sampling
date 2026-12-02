package sampling
import "math"
type inputCheck struct {
	bad          bool
	name, reason string
}
func checkInputs(checks ...inputCheck) error {
	for _, c := range checks {
		if c.bad {
			return &InvalidInputError{Name: c.name, Reason: c.reason}
		}
	}
	return nil
}
func checkInterval[T Float](lower, upper T) error {
	return checkInputs(
		inputCheck{isNaN(lower), "lower", "must not be NaN"},
		inputCheck{isNaN(upper), "upper", "must not be NaN"},
		inputCheck{lower >= upper, "upper", "must be above lower"})
}
func uniformProposal[T Float](lo, hi T, logRatio func(T) T, rng RandomSource) (T, error) {
	width := hi - lo
	for range RoundLimit {
		u := UniformOpen[T](rng.NextU64())
		z := fmin(lo+T(width*u), hi)
		if ln(UniformFine[T](rng)) <= logRatio(z) {
			return z, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "normal_truncated rejected every round"}
}
func truncatedCore[T Float](lo, hi T, rng RandomSource) (T, error) {
	width := hi - lo
	if lo >= 0 && width <= T(1)/fmax(lo, T(1)) {
		lo2 := lo * lo
		return uniformProposal(lo, hi, func(z T) T { return T(lo2-T(z*z)) * T(0.5) }, rng)
	}
	if lo < 0 && width < sqrt(T(2)*fromF64[T](math.Pi)) {
		return uniformProposal(lo, hi, func(z T) T { return -T(T(0.5)*z) * z }, rng)
	}
	for range RoundLimit {
		var z T
		var err error
		if lo >= 0 {
			z, err = NormalTail(lo, rng)
		} else {
			z, err = StandardNormal[T](rng)
		}
		if err != nil {
			return 0, err
		}
		if z >= lo && z <= hi {
			return z, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "normal_truncated rejected every round"}
}
// NormalTruncated returns dimensionless N(0,1) conditioned on lower <= x <= upper. Uniform or tail rejection uses log acceptance -x²/2 (relative to the interval mode). InvalidInputError names lower/upper for NaN or unordered ends, or a for <<cut 79 chars by kit>>
func NormalTruncated[T Float](lower, upper T, rng RandomSource) (T, error) {
	if err := checkInterval(lower, upper); err != nil {
		return 0, err
	}
	if upper <= 0 {
		z, err := truncatedCore(-upper, -lower, rng)
		return -z, err
	}
	return truncatedCore(lower, upper, rng)
}
// NormalBetween returns clamp(mean+stdDev*z,lower,upper) in mean units, with z truncated to the standardized interval. InvalidInputError checks finite mean then finite positive std_dev, then the interval. NoValueError reports a nonfinite r <<cut 47 chars by kit>>
func NormalBetween[T Float](mean, stdDev, lower, upper T, rng RandomSource) (T, error) {
	if err := checkInputs(
		inputCheck{!isFinite(mean), "mean", "must be finite"},
		inputCheck{!isFinite(stdDev) || stdDev <= 0, "std_dev", "must be finite and above 0"}); err != nil {
		return 0, err
	}
	z, err := NormalTruncated((lower-mean)/stdDev, (upper-mean)/stdDev, rng)
	if err != nil {
		return 0, err
	}
	y := fmin(fmax(mean+T(stdDev*z), lower), upper)
	return finiteGammaValue(y, "normal_between result is not finite")
}
func checkCovariance[T Float](covariance []T, n int, lower []T) error {
	if n <= 0 || uint(n) > ^uint(0)/uint(n) {
		return &InvalidInputError{Name: "n", Reason: "must be at least 1 and n * n must fit"}
	}
	if err := checkInputs(
		inputCheck{uint(len(covariance)) != uint(n)*uint(n), "covariance", "must have n * n entries"},
		inputCheck{uint(len(lower)) != uint(n)*uint(n), "lower", "must have n * n entries"}); err != nil {
		return err
	}
	for _, c := range covariance {
		if !isFinite(c) {
			return &InvalidInputError{Name: "covariance", Reason: "must be finite"}
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j < i; j++ {
			if covariance[i*n+j] != covariance[j*n+i] {
				return &InvalidInputError{Name: "covariance", Reason: "must be exactly symmetric"}
			}
		}
	}
	return nil
}
// CholeskyLower writes row-major L with covariance=L*Lᵀ; L has square-root covariance units. InvalidInputError checks n, covariance length, lower length, finite covariance, exact symmetry, then positive definiteness. Upper entries are clea <<cut 4 chars by kit>>
func CholeskyLower[T Float](covariance []T, n int, lower []T) error {
	if err := checkCovariance(covariance, n, lower); err != nil {
		return err
	}
	clear(lower)
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			s := covariance[i*n+j]
			for k := 0; k < j; k++ {
				s -= T(lower[i*n+k] * lower[j*n+k])
			}
			if i == j {
				if s <= 0 || !isFinite(s) {
					return &InvalidInputError{Name: "covariance", Reason: "must be positive definite"}
				}
				lower[i*n+i] = sqrt(s)
			} else {
				lower[i*n+j] = s / lower[j*n+j]
			}
		}
	}
	return nil
}
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 59 bytes)
