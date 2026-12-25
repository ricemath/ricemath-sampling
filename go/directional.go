package sampling

import "math"

// SmallConcentration is the concentration below which VonMises uses the uniform proposal.
const SmallConcentration = 1e-3

// MaxConcentration is the largest concentration that VonMises accepts.
const MaxConcentration = 1e15

// vonMisesTries is the try limit of the rejection loops.
const vonMisesTries = 10000

func atan[T Float](x T) T { return T(math.Atan(float64(x))) }

// wrapAngle brings an angle into (-pi, pi]; an angle already in range is unchanged.
func wrapAngle[T Float](w T) T {
	pi := fromF64[T](math.Pi)
	if w > -pi && w <= pi {
		return w
	}
	twoPi := T(2) * pi
	t := pi - w
	r := t - T(twoPi*floor(T(t/twoPi)))
	return pi - r
}

func vonMisesSmall[T Float](k T, rng RandomSource) (T, error) {
	pi := fromF64[T](math.Pi)
	for range vonMisesTries {
		a := UniformOpen[T](rng.NextU64())
		b := UniformOpen[T](rng.NextU64())
		x := T(pi * T(T(2)*a-T(1)))
		if b < exp(T(k*(cos(x)-T(1)))) {
			return x, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "von_mises: uniform proposal did not accept"}
}

func vonMisesLarge[T Float](k T, rng RandomSource) (T, error) {
	pi := fromF64[T](math.Pi)
	half := T(0.5)
	q := T(T(half*half) / T(k*k))
	r1 := sqrt(T(1) + q)
	sMinus1 := T(half/k) + T(q/(r1+T(1)))
	ratio := sqrt(T(sMinus1 / (sMinus1 + T(2))))
	for range vonMisesTries {
		a := UniformOpen[T](rng.NextU64())
		b := UniformOpen[T](rng.NextU64())
		u := a - half
		x := T(2) * atan(T(ratio*tan(T(pi*u))))
		h := sin(T(x * half))
		y := T(k * (sMinus1 + T(T(2)*T(h*h))))
		if b < T(y*exp(T(1)-y)) {
			return x, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "von_mises: wrapped Cauchy proposal did not accept"}
}

// VonMises returns a random direction in radians in (-pi, pi] from the von Mises distribution with the given location (radians) and concentration (no unit). Concentration 0 gives a uniform direction. Each try draws two UniformOpen words. InvalidInputError names location (not finite) or concentration (not finite, below 0 or above MaxConcentration), checked in that order before any draw; NoConvergenceError reports the try limit of 10000.
func VonMises[T Float](location, concentration T, rng RandomSource) (T, error) {
	if err := checkInputs(
		inputCheck{!isFinite(location), "location", "must be finite"},
		inputCheck{!isFinite(concentration) || concentration < 0 || float64(concentration) > MaxConcentration, "concentration", "must be finite, at least 0 and at most 1e15"}); err != nil {
		return 0, err
	}
	var x T
	var err error
	if float64(concentration) < SmallConcentration {
		x, err = vonMisesSmall(concentration, rng)
	} else {
		x, err = vonMisesLarge(concentration, rng)
	}
	if err != nil {
		return 0, err
	}
	return wrapAngle(location + x), nil
}
