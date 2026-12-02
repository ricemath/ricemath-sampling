package sampling

import "math"

// RoundLimit bounds rejected rounds in StandardNormal and NormalTail.
const RoundLimit = 1000

func tableAt[T Float](table *[zigguratLayers + 1]uint64, index int) T {
	if index < 0 || index >= len(table) {
		return 0
	}
	return fromF64[T](math.Float64frombits(table[index]))
}

func layerUniform[T Float](word uint64) T {
	m := digits[T]()
	return scalePow2(exactFromU64[T](word>>(64-m)), -m)
}

func withSign[T Float](x T, negative bool) T {
	if negative {
		return -x
	}
	return x
}

// StandardNormal returns a dimensionless N(0,1) sample by a 256-layer ziggurat.
// One word selects layer (bits 0..7), sign (bit 8), and u (top M bits times 2^-M).
// The rectangle uses x=u*X[i]; a miss draws NormalTail(X[1]) for layer zero,
// or UniformOpen for the wedge F[i]+u2*(F[i+1]-F[i]) < exp(-x*x/2).
// NoConvergenceError reports RoundLimit rejected rounds, including tail rejection.
func StandardNormal[T Float](rng RandomSource) (T, error) {
	for range RoundLimit {
		word := rng.NextU64()
		index, negative := int(word&0xff), (word>>8)&1 != 0
		x := layerUniform[T](word) * tableAt[T](&zigguratX, index)
		if x < tableAt[T](&zigguratX, index+1) {
			return withSign(x, negative), nil
		}
		if index == 0 {
			tail, err := NormalTail(tableAt[T](&zigguratX, 1), rng)
			if err != nil {
				return 0, err
			}
			return withSign(tail, negative), nil
		}
		u := UniformOpen[T](rng.NextU64())
		left, right := tableAt[T](&zigguratF, index), tableAt[T](&zigguratF, index+1)
		y := left + T(u*(right-left))
		if y < exp(-T(T(0.5)*x)*x) {
			return withSign(x, negative), nil
		}
	}
	return 0, &NoConvergenceError{Reason: "standard_normal rejected every round"}
}

func checkNormal[T Float](mean, standardDeviation T) error {
	if !isFinite(mean) {
		return &InvalidInputError{Name: "mean", Reason: "must be finite"}
	}
	if !isFinite(standardDeviation) {
		return &InvalidInputError{Name: "standard_deviation", Reason: "must be finite"}
	}
	if standardDeviation < 0 {
		return &InvalidInputError{Name: "standard_deviation", Reason: "must be at least 0"}
	}
	return nil
}

// Normal returns mean+standardDeviation*z in mean units, z from StandardNormal.
// InvalidInputError names mean first, then standard_deviation, for nonfinite inputs
// or a negative deviation, before any draw. Zero deviation still draws z.
// NoValueError reports a nonfinite result; NoConvergenceError propagates rejection.
func Normal[T Float](mean, standardDeviation T, rng RandomSource) (T, error) {
	if err := checkNormal(mean, standardDeviation); err != nil {
		return 0, err
	}
	z, err := StandardNormal[T](rng)
	if err != nil {
		return 0, err
	}
	y := T(standardDeviation*z) + mean
	if !isFinite(y) {
		return 0, &NoValueError{Reason: "normal result is not finite"}
	}
	return y, nil
}

func checkNormalTail[T Float](a T) error {
	if !isFinite(a) {
		return &InvalidInputError{Name: "a", Reason: "must be finite"}
	}
	if a < 0 {
		return &InvalidInputError{Name: "a", Reason: "must be at least 0"}
	}
	if a > 0x1p32 {
		return &InvalidInputError{Name: "a", Reason: "must be at most 2^32"}
	}
	return nil
}

// NormalTail returns a dimensionless N(0,1) sample conditioned above a.
// With lam=(a+sqrt(a*a+4))/2, each round draws two UniformFine values,
// sets x=a-ln(u1)/lam and accepts ln(u2)<=-(x-lam)^2/2.
// InvalidInputError names a for a nonfinite value or a value outside [0,2^32],
// before draws; NoConvergenceError reports RoundLimit rejected rounds.
func NormalTail[T Float](a T, rng RandomSource) (T, error) {
	if err := checkNormalTail(a); err != nil {
		return 0, err
	}
	lam := T(a+sqrt(T(a*a)+T(4))) * T(0.5)
	for range RoundLimit {
		e := -ln(UniformFine[T](rng))
		t := e / lam
		x := a + t
		u := UniformFine[T](rng)
		d := x - lam
		if ln(u) <= -T(T(0.5)*d)*d {
			return x, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "normal_tail rejected every round"}
}
