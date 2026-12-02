package sampling

import "math"

// Abs and floor are exact; sqrt is correctly rounded (including float32).
// Scaling and representation helpers use exact binary operations for normal results.
// Transcendentals use Go math algorithms rather than Rust libm; float32 is
// evaluated in float64 then rounded. Fixture tolerances apply, not bit identity.
func is32[T Float]() bool { return T(1+0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return T(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func isFinite[T Float](x T) bool { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func floor[T Float](x T) T       { return T(math.Floor(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }

//nolint:revive // Match the Rust Float method named in the port contract.
func exp_m1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T     { return T(math.Log(float64(x))) }

//nolint:revive // Match the Rust Float method named in the port contract.
func ln_1p[T Float](x T) T            { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T              { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T              { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T              { return T(math.Tan(float64(x))) }
func powf[T Float](x, y T) T          { return T(math.Pow(float64(x), float64(y))) }
func scalePow2[T Float](x T, n int) T { return T(math.Ldexp(float64(x), n)) }
func digits[T Float]() int {
	if is32[T]() {
		return 24
	}
	return 53
}

func decompose[T Float](v T) (uint64, int) {
	if !isFinite(v) {
		return 0, 0
	}
	word, m, bias := math.Float64bits(float64(v))&^(uint64(1)<<63), 52, 1075
	if is32[T]() {
		word, m, bias = uint64(math.Float32bits(float32(v))&^(uint32(1)<<31)), 23, 150
	}
	field, frac := int((word>>m)&0x7ff), word&((1<<m)-1)
	if field == 0 {
		if frac == 0 {
			return 0, 0
		}
		return frac, 1 - bias
	}
	return frac | (1 << m), field - bias
}

func floorToU64[T Float](v T) (uint64, bool) {
	f := math.Floor(float64(v))
	if f >= 0 && f < 0x1p64 {
		return uint64(f), true
	}
	return 0, false
}
