package sampling

import (
	"fmt"
	"math"
	"slices"
	"strings"
	"testing"
)

type constantSource struct{ word, calls uint64 }

func (r *constantSource) NextU64() uint64 { r.calls++; return r.word }
func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}
func openAt[T Float](v string) T { return UniformOpen[T](integer(v[1:])) }

// sampleAt preserves the fixture's inclusive sample index and stops on error.
func sampleAt[V any](v string, draw func(RandomSource) (V, error)) (V, error) {
	r, index := seeded(v)
	for range index {
		if _, err := draw(r); err != nil {
			var zero V
			return zero, err
		}
	}
	return draw(r)
}

func checkReport(t *testing.T, r replayReport, rows, errors, x int) {
	t.Helper()
	t.Logf("replay: %+v", r)
	require(t, r.Rows == rows && r.ErrorRows == errors && r.XRows == x && r.Worst <= 0, r)
}

func replayUniform[T Float](t *testing.T) {
	t.Helper()
	checkReport(t, replay(t.Errorf, "uniform_open", func(v string, _ []T) (T, error) { return openAt[T](v), nil }), 12, 0, 0)
	checkReport(t, replay(t.Errorf, "uniform_fine", func(v string, _ []T) (T, error) {
		return sampleAt(v, func(r RandomSource) (T, error) { return UniformFine[T](r), nil })
	}), 29, 0, 29)
}
func TestReplayF64(t *testing.T) { replayUniform[float64](t) }
func TestReplayF32(t *testing.T) { replayUniform[float32](t) }
func belowAt(v string, a []string) ([]uint64, error) {
	last, err := sampleAt(v, func(r RandomSource) (uint64, error) { return UniformBelow(integer(a[0]), r) })
	return []uint64{last}, err
}

func sequence(n int) []uint64 {
	items := make([]uint64, n)
	for i := range items {
		items[i] = uint64(i)
	}
	return items
}

func TestReplayIntegers(t *testing.T) {
	checkReport(t, replayInts(t.Errorf, "uniform_below", belowAt), 101, 1, 0)
	checkReport(t, replayInts(t.Errorf, "shuffle", func(v string, a []string) ([]uint64, error) {
		r, _ := seeded(v)
		items := sequence(indexNumber(a[0]))
		return items, Shuffle(items, r)
	}), 18, 0, 0)
}

func TestRandomSourceMatchesOracle(t *testing.T) {
	checkReport(t, replayInts(t.Errorf, "splitmix64", func(v string, _ []string) ([]uint64, error) {
		r, _ := seeded(v)
		return []uint64{r.NextU64(), r.NextU64(), r.NextU64(), r.NextU64()}, nil
	}), 3, 0, 0)
}

func TestUniformOpenEndsAndSymmetry(t *testing.T) {
	require(t, math.Float64bits(exactFromU64[float64]((1<<53)-1)) == math.Float64bits((1<<53)-1) && math.Float32bits(exactFromU64[float32]((1<<24)-1)) == math.Float32bits((1<<24)-1), "conversion")
	require(t, math.Float64bits(UniformOpen[float64](0)) == math.Float64bits(0x1p-53) && math.Float64bits(UniformOpen[float64](^uint64(0))) == math.Float64bits(1-0x1p-53) && math.Float32bits(UniformOpen[float32](0)) == math.Float32bits(0x1p-24) && math.Float32bits(UniformOpen[float32](^uint64(0))) == math.Float32bits(1-0x1p-24), "endpoints")
	r := &splitMix64{11}
	for range 1000 {
		b := r.NextU64()
		require(t, math.Float64bits(UniformOpen[float64](b)+UniformOpen[float64](^b)) == math.Float64bits(1), "symmetry")
	}
}

func TestUniformFineRangeAndBinades(t *testing.T) {
	zero := &constantSource{}
	require(t, math.Float64bits(UniformFine[float64](zero)) == math.Float64bits(0x1p-1022) && zero.calls == 17, zero)
	zero.calls = 0
	require(t, math.Float32bits(UniformFine[float32](zero)) == math.Float32bits(0x1p-126) && zero.calls == 3, zero)
	r := &splitMix64{5}
	counts := [4]int{}
	sum := 0.0
	for range 40000 {
		u := UniformFine[float64](r)
		require(t, u > 0 && u < 1, u)
		sum += u
		z := int(math.Floor(-math.Log2(u)))
		if z < 4 {
			counts[z]++
		}
	}
	for k, c := range counts {
		p := math.Ldexp(1, -k-1)
		require(t, math.Abs(float64(c)-40000*p) < 5*math.Sqrt(40000*p*(1-p)), counts)
	}
	require(t, math.Abs(sum/40000-0.5) < 0.01, sum)
}

func frequencies[V comparable](n int, f func() V) map[V]int {
	counts := map[V]int{}
	for range n {
		counts[f()]++
	}
	return counts
}

func TestUniformBelowRangeBiasAndErrors(t *testing.T) {
	r := &splitMix64{9}
	counts := frequencies(70000, func() uint64 { return must(UniformBelow(7, r)) })
	chi := 0.0
	for v, c := range counts {
		require(t, v < 7, v)
		d := float64(c) - 10000
		chi += d * d / 10000
	}
	require(t, len(counts) == 7 && chi < 30, chi)
	zero := &constantSource{}
	_, err := UniformBelow(0, zero)
	require(t, errorMatches("InvalidInput:n", err) && zero.calls == 0, err, zero)
	_, err = UniformBelow(3, zero)
	require(t, errorMatches("NoConvergence", err) && zero.calls == BelowRoundLimit, err, zero)
	v, err := UniformBelow(1, zero)
	require(t, err == nil && v == 0 && zero.calls == BelowRoundLimit+1, v, err, zero)
}

func TestShuffleUniformPermutation(t *testing.T) {
	r := &splitMix64{1}
	seen := frequencies(60000, func() [3]int { v := [3]int{0, 1, 2}; require(t, Shuffle(v[:], r) == nil, v); return v })
	require(t, len(seen) == 6, seen)
	for _, c := range seen {
		require(t, c > 9500 && c < 10500, seen)
	}
	items := sequence(100)
	count := &constantSource{word: ^uint64(0)}
	require(t, Shuffle(items, count) == nil && count.calls == 99, count)
	slices.Sort(items)
	require(t, slices.Equal(items, sequence(100)), items)
	require(t, Shuffle([]int(nil), count) == nil && Shuffle([]int{1}, count) == nil && count.calls == 99, count)
}

func TestReplayRejectsWrongValuesAndMissingRows(t *testing.T) {
	var messages []string
	capture := replayLogger(func(format string, args ...any) { messages = append(messages, fmt.Sprintf(format, args...)) })
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		replay(capture, "uniform_open", func(v string, _ []float64) (float64, error) { return openAt[float64](v) * factor, nil })
	}
	replay(capture, "missing", func(_ string, _ []float64) (float64, error) { return 0, nil })
	replayInts(capture, "missing", belowAt)
	require(t, len(messages) == 4 && !slices.ContainsFunc(messages, func(s string) bool { return !strings.HasPrefix(s, "failed rows") }), messages)
}

// Float helpers cover both representations, including named types and special values.
func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct{ got, want T }{
		{abs(T(-2)), 2},
		{floor(T(-1.5)), -2},
		{sqrt(T(4)), 2},
		{exp(T(0)), 1},
		{expM1(T(0)), 0},
		{ln(T(1)), 0},
		{ln1p(T(0)), 0},
		{sin(T(0)), 0},
		{cos(T(0)), 1},
		{tan(T(0)), 0},
		{powf(T(4), T(0.5)), 2},
		{fmin(T(2), T(3)), 2},
		{fmax(T(2), T(3)), 3},
		{scalePow2(T(3), -2), 0.75},
		{epsilon[T](), fromF64[T](math.Ldexp(1, 1-digits[T]()))},
	} {
		require(t, math.Float64bits(float64(c.got)) == math.Float64bits(float64(c.want)), c)
	}
	nan := fromF64[T](math.NaN())
	require(t, fmin(nan, T(1)) == 1 && fmax(nan, T(1)) == 1 && isNaN(fmin(T(1), nan)) && isNaN(fmax(T(1), nan)), "NaN selection")
	require(t, !isFinite(nan) && !isFinite(fromF64[T](math.Inf(1))) && isFinite(T(1)), "finite")
	sig, exponent := decompose(T(-0.75))
	require(t, sig == uint64(3)<<(digits[T]()-2) && exponent == -digits[T](), sig, exponent)
	tiny := fromF64[T](math.Ldexp(1, choose(is32[T](), -149, -1074)))
	sig, exponent = decompose(tiny)
	require(t, sig == 1 && exponent == choose(is32[T](), -149, -1074), sig, exponent)
	for _, v := range []T{0, nan, fromF64[T](math.Inf(1))} {
		sig, exponent = decompose(v)
		require(t, sig == 0 && exponent == 0, v)
	}
	for _, v := range []T{T(-0.5), nan, fromF64[T](0x1p64)} {
		_, ok := floorToU64(v)
		require(t, !ok, v)
	}
	v, ok := floorToU64(T(2.75))
	require(t, ok && v == 2, v, ok)
}

func TestUniformFloatHelpers(t *testing.T) {
	type named32 float32
	type named64 float64
	testFloatHelpers[float32](t)
	testFloatHelpers[float64](t)
	testFloatHelpers[named32](t)
	testFloatHelpers[named64](t)
}
