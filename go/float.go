package sampling

import "math"

// Abs/floor are exact and sqrt correctly rounded, also for float32. Scaling
// is exact for normal results. Other math wrappers use Go algorithms rather
// than libm (float32 via float64); agreement is within fixture tolerances.
func is32[T Float]() bool          { return T(1+0x1p-24) == T(1) }
func epsilon[T Float]() T          { return scalePow2(T(1), 1-digits[T]()) }
func fromF64[T Float](v float64) T { return T(v) }
func choose[V any](condition bool, x, y V) V {
	if condition {
		return x
	}
	return y
}
func fmin[T Float](x, y T) T          { return choose(x < y, x, y) }
func fmax[T Float](x, y T) T          { return choose(x > y, x, y) }
func isFinite[T Float](x T) bool      { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool         { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T              { return T(math.Abs(float64(x))) }
func floor[T Float](x T) T            { return T(math.Floor(float64(x))) }
func sqrt[T Float](x T) T             { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T              { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T            { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T               { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T             { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T              { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T              { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T              { return T(math.Tan(float64(x))) }
func powf[T Float](x, y T) T          { return T(math.Pow(float64(x), float64(y))) }
func scalePow2[T Float](x T, n int) T { return T(math.Ldexp(float64(x), n)) }
func digits[T Float]() int            { return choose(is32[T](), 24, 53) }
func decompose[T Float](v T) (uint64, int) {
	if !isFinite(v) || abs(v) <= 0 {
		return 0, 0
	}
	_, exp := math.Frexp(float64(v))
	exp = max(exp-digits[T](), choose(is32[T](), -149, -1074))
	return uint64(math.Ldexp(math.Abs(float64(v)), -exp)), exp
}

func floorToU64[T Float](v T) (uint64, bool) {
	f := math.Floor(float64(v))
	if f >= 0 && f < 0x1p64 {
		return uint64(f), true
	}
	return 0, false
}
