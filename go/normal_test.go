package sampling

import (
	"errors"
	"math"
	"testing"
)

// Given fixture words, replay all three normal functions against routes O and X.
func replayNormal[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name            string
		draw            func([]T, RandomSource) (T, error)
		rows, errors, x int
	}{
		{"standard_normal", func(_ []T, r RandomSource) (T, error) { return StandardNormal[T](r) }, 66, 0, 66},
		{"normal", func(a []T, r RandomSource) (T, error) { return Normal(a[0], a[1], r) }, choose(is32[T](), 52, 63), choose(is32[T](), 4, 3), choose(is32[T](), 48, 60)},
		{"normal_tail", func(a []T, r RandomSource) (T, error) { return NormalTail(a[0], r) }, 117, 3, 114},
	} {
		report := replay(t.Errorf, tc.name, func(v string, a []T) (T, error) {
			return sampleAt(v, func(r RandomSource) (T, error) { return tc.draw(a, r) })
		})
		t.Logf("%s replay: %+v", tc.name, report)
		require(t, report.Rows == tc.rows && report.ErrorRows == tc.errors && report.XRows == tc.x && isFinite(report.Worst), report)
		total += report.Rows
	}
	require(t, total == choose(is32[T](), 235, 246), total)
}

func TestNormalReplayF64(t *testing.T) { replayNormal[float64](t) }
func TestNormalReplayF32(t *testing.T) { replayNormal[float32](t) }

func normalSameSeed[T Float](t *testing.T) {
	a, b := &splitMix64{42}, &splitMix64{42}
	for range 16 {
		for _, draw := range []func(RandomSource) (T, error){
			StandardNormal[T],
			func(r RandomSource) (T, error) { return Normal(T(3), T(0.5), r) },
			func(r RandomSource) (T, error) { return NormalTail(T(1), r) },
		} {
			x, y := must(draw(a)), must(draw(b))
			require(t, math.Float64bits(float64(x)) == math.Float64bits(float64(y)), x, y)
		}
	}
}

func normalMoments[T Float](t *testing.T) {
	r := &splitMix64{1}
	sum, squares, negative := 0.0, 0.0, 0
	for range 20000 {
		z := float64(must(StandardNormal[T](r)))
		sum += z
		squares += z * z
		if z < 0 {
			negative++
		}
	}
	mean := sum / 20000
	variance := squares/20000 - mean*mean
	require(t, math.Abs(mean) < 0.03 && math.Abs(variance-1) < 0.04 && math.Abs(float64(negative)/20000-0.5) < 0.02, mean, variance, negative)
}

func normalTailProperties[T Float](t *testing.T) {
	for k, a := range []T{0, 1, 4, 10, 1000} {
		r := &splitMix64{uint64(k) + 4}
		for range 1000 {
			require(t, must(NormalTail(a, r)) >= a, a)
		}
	}
	r, sum := &splitMix64{4}, 0.0
	for range 10000 {
		x := must(NormalTail(T(4), r))
		require(t, x >= 4, x)
		sum += float64(x)
	}
	require(t, math.Abs(sum/10000-4.2256) < 0.01, sum/10000)
	for _, word := range []uint64{0, ^uint64(0)} {
		for _, draw := range []func(RandomSource) (T, error){
			StandardNormal[T],
			func(r RandomSource) (T, error) { return Normal(T(0), T(1), r) },
			func(r RandomSource) (T, error) { return NormalTail(T(0), r) },
			func(r RandomSource) (T, error) { return NormalTail(T(4), r) },
		} {
			_, err := draw(&constantSource{word: word})
			require(t, err == nil || errors.Is(err, ErrNoConvergence), err)
		}
	}
}

func normalInputErrors[T Float](t *testing.T) {
	nan, inf := fromF64[T](math.NaN()), fromF64[T](math.Inf(1))
	r := &constantSource{}
	for _, tc := range []struct {
		mean, sd     T
		name, reason string
	}{
		{nan, 1, "mean", "must be finite"},
		{inf, 1, "mean", "must be finite"},
		{-inf, nan, "mean", "must be finite"},
		{0, nan, "standard_deviation", "must be finite"},
		{0, inf, "standard_deviation", "must be finite"},
		{0, -inf, "standard_deviation", "must be finite"},
		{0, -1, "standard_deviation", "must be at least 0"},
	} {
		_, err := Normal(tc.mean, tc.sd, r)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == tc.name && invalid.Reason == tc.reason && r.calls == 0, err, r)
	}
	for _, tc := range []struct {
		a      T
		reason string
	}{
		{nan, "must be finite"},
		{inf, "must be finite"},
		{-inf, "must be finite"},
		{-1, "must be at least 0"},
		{0x1p33, "must be at most 2^32"},
	} {
		_, err := NormalTail(tc.a, r)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "a" && invalid.Reason == tc.reason && r.calls == 0, err, r)
	}
	_, err := NormalTail(T(0x1p32), r)
	require(t, (err == nil || errors.Is(err, ErrNoConvergence)) && r.calls > 0, err, r)
	r.calls = 0
	y := must(Normal(T(4), T(0), r))
	require(t, math.Float64bits(float64(y)) == math.Float64bits(4) && r.calls > 0, y, r)
	z := must(StandardNormal[T](&constantSource{}))
	require(t, math.Float64bits(float64(z)) == 0, z)
}

func normalRouteP[T Float](t *testing.T) {
	normalSameSeed[T](t)
	normalMoments[T](t)
	normalTailProperties[T](t)
	normalInputErrors[T](t)
}

func TestNormalRoutePF64(t *testing.T) { normalRouteP[float64](t) }
func TestNormalRoutePF32(t *testing.T) { normalRouteP[float32](t) }

// Each four-word cycle proposes a distant tail and a near-one acceptance uniform.
type rejectingTail struct{ calls int }

func (r *rejectingTail) NextU64() uint64 {
	r.calls++
	switch (r.calls - 1) % 4 {
	case 0:
		return 1
	case 1:
		return 0
	default:
		return ^uint64(0)
	}
}

func normalRoundLimit[T Float](t *testing.T) {
	r := &constantSource{word: ^uint64(0)}
	_, err := StandardNormal[T](r)
	var convergence *NoConvergenceError
	require(t, errors.As(err, &convergence) && convergence.Reason == "standard_normal rejected every round" && r.calls == 2*RoundLimit, err, r)
	tail := &rejectingTail{}
	_, err = NormalTail(T(0), tail)
	require(t, errors.As(err, &convergence) && convergence.Reason == "normal_tail rejected every round" && tail.calls == 4*RoundLimit, err, tail)
}

func TestNormalRoundLimitIs1000(t *testing.T) {
	require(t, RoundLimit == 1000, RoundLimit)
	normalRoundLimit[float64](t)
	normalRoundLimit[float32](t)
}

// A forced first word selects a branch; subsequent draws come from the delegate.
type normalFirstWord struct {
	word  uint64
	first bool
	rest  RandomSource
}

func (r *normalFirstWord) NextU64() uint64 {
	if !r.first {
		r.first = true
		return r.word
	}
	return r.rest.NextU64()
}

func normalBranchEdges[T Float](t *testing.T) {
	for _, negative := range []bool{false, true} {
		// The largest layer-zero proposal misses its rectangle and enters the tail.
		word := (^uint64(0) &^ 0x1ff) | choose(negative, uint64(0x100), uint64(0))
		rest := &constantSource{word: 1 << 63}
		r := &normalFirstWord{word: word, rest: rest}
		got := must(StandardNormal[T](r))
		expectedSource := &constantSource{word: 1 << 63}
		expected := must(NormalTail(tableAt[T](&zigguratX, 1), expectedSource))
		if negative {
			expected = -expected
		}
		require(t, math.Float64bits(float64(got)) == math.Float64bits(float64(expected)) && rest.calls == expectedSource.calls, got, expected, rest)
	}
	tail := &rejectingTail{}
	r := &normalFirstWord{word: ^uint64(0) &^ 0x1ff, rest: tail}
	_, err := StandardNormal[T](r)
	var convergence *NoConvergenceError
	require(t, errors.As(err, &convergence) && convergence.Reason == "normal_tail rejected every round" && tail.calls == 4*RoundLimit, err, tail)
	_, err = Normal(T(4), T(0), &constantSource{word: ^uint64(0)})
	require(t, errors.As(err, &convergence) && convergence.Reason == "standard_normal rejected every round", err)
	largest := fromF64[T](choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	_, err = Normal(largest, largest, &constantSource{word: (1 << 63) | 1})
	var noValue *NoValueError
	require(t, errors.As(err, &noValue) && noValue.Reason == "normal result is not finite", err)
}

func TestStandardNormalBranchEdges(t *testing.T) {
	normalBranchEdges[float64](t)
	normalBranchEdges[float32](t)
}
