package sampling

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strings"
	"testing"
)

type constantSource struct {
	word  uint64
	calls int
}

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
	var last V
	var err error
	for i := 0; i <= index; i++ {
		last, err = draw(r)
		if err != nil {
			break
		}
	}
	return last, err
}

func checkReport(t *testing.T, r replayReport, rows, errors, x int) {
	t.Helper()
	t.Logf("replay: %+v", r)
	require(t, r.Rows == rows && r.ErrorRows == errors && r.XRows == x && r.Worst <= 0, r)
}

func replayUniform[T Float](t *testing.T) {
	t.Helper()
	checkReport(t, replay(t, "uniform_open", func(v string, _ []T) (T, error) { return openAt[T](v), nil }), 12, 0, 0)
	checkReport(t, replay(t, "uniform_fine", func(v string, _ []T) (T, error) {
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
	checkReport(t, replayInts(t, "uniform_below", belowAt), 101, 1, 0)
	checkReport(t, replayInts(t, "shuffle", func(v string, a []string) ([]uint64, error) {
		r, _ := seeded(v)
		items := sequence(indexNumber(a[0]))
		return items, Shuffle(items, r)
	}), 18, 0, 0)
}

func TestRandomSourceMatchesOracle(t *testing.T) {
	checkReport(t, replayInts(t, "splitmix64", func(v string, _ []string) ([]uint64, error) {
		r, _ := seeded(v)
		return []uint64{r.NextU64(), r.NextU64(), r.NextU64(), r.NextU64()}, nil
	}), 3, 0, 0)
}

func TestUniformOpenEndsAndSymmetry(t *testing.T) {
	require(t, math.Float64bits(UniformOpen[float64](0)) == math.Float64bits(0x1p-53) && math.Float64bits(UniformOpen[float64](^uint64(0))) == math.Float64bits(1-0x1p-53) && math.Float32bits(UniformOpen[float32](0)) == math.Float32bits(0x1p-24) && math.Float32bits(UniformOpen[float32](^uint64(0))) == math.Float32bits(1-0x1p-24), "endpoints")
	r := &splitMix64{11}
	for range 1000 {
		b := r.NextU64()
		require(t, math.Float64bits(UniformOpen[float64](b)+UniformOpen[float64](^b)) == math.Float64bits(1), "symmetry")
	}
}

func TestUniformFineRangeAndBinades(t *testing.T) {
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
	var invalid *InvalidInputError
	require(t, errors.As(err, &invalid) && invalid.Name == "n" && zero.calls == 0, err, zero)
	_, err = UniformBelow(3, zero)
	require(t, errors.Is(err, ErrNoConvergence) && zero.calls == BelowRoundLimit, err, zero)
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

func TestUniformExactConversionAndZeroSourceEnds(t *testing.T) {
	require(t, math.Float64bits(exactFromU64[float64]((1<<53)-1)) == math.Float64bits((1<<53)-1) && math.Float32bits(exactFromU64[float32]((1<<24)-1)) == math.Float32bits((1<<24)-1), "conversion")
	r := &constantSource{}
	require(t, math.Float64bits(UniformFine[float64](r)) == math.Float64bits(0x1p-1022) && r.calls == 17, r)
	r.calls = 0
	require(t, math.Float32bits(UniformFine[float32](r)) == math.Float32bits(0x1p-126) && r.calls == 3, r)
}

func TestFloatHelpers(t *testing.T) {
	require(t, !slices.ContainsFunc([]float64{abs(-2.0), floor(2.5), sqrt(4.0), exp(ln(2.0)), powf(4.0, 0.5), fromF64[float64](2)}, func(v float64) bool { return math.Abs(v-2) >= 1e-15 }), "wrappers")
	require(t, isNaN(math.NaN()) && !isFinite(math.Inf(1)) && isFinite(1.0) && isNaN(fmin(1.0, math.NaN())) && isNaN(fmax(1.0, math.NaN())), "flags")
	require(t, fmin(math.NaN(), 2.0) > 1 && fmax(math.NaN(), 2.0) > 1 && math.Abs(expM1(0.0)+ln1p(0.0)+sin(0.0)+tan(0.0)+cos(0.0)-1) < 1e-15, "wrappers")
	sig, e := decompose(-0.75)
	require(t, sig == 3<<51 && e == -53, sig, e)
	sig, e = decompose(float32(math.SmallestNonzeroFloat32))
	require(t, sig == 1 && e == -149, sig, e)
	n, ok := floorToU64(2.75)
	require(t, ok && n == 2, n)
	_, ok = floorToU64(math.NaN())
	require(t, !ok, "NaN floor")
}

type replayFailure struct{ messages []string }

func (r *replayFailure) Errorf(format string, args ...any) {
	r.messages = append(r.messages, fmt.Sprintf(format, args...))
}

func TestReplayRejectsWrongValuesAndMissingRows(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		r := &replayFailure{}
		replay(r, "uniform_open", func(v string, _ []float64) (float64, error) { return openAt[float64](v) * factor, nil })
		require(t, len(r.messages) == 1 && strings.HasPrefix(r.messages[0], "failed rows"), r)
	}
	r := &replayFailure{}
	replay(r, "missing", func(_ string, _ []float64) (float64, error) { return 0, nil })
	replayInts(r, "missing", belowAt)
	require(t, len(r.messages) == 2, r)
}
