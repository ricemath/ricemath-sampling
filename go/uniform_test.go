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
func fineAt[T Float](v string) T {
	r, index := seeded(v)
	var last T
	for i := 0; i <= index; i++ {
		last = UniformFine[T](r)
	}
	return last
}

func replayUniform[T Float](t *testing.T) {
	t.Helper()
	for _, item := range []struct {
		name    string
		fn      func(string) T
		rows, x int
	}{{"uniform_open", openAt[T], 12, 0}, {"uniform_fine", fineAt[T], 29, 29}} {
		report := replay(t, item.name, func(v string, _ []T) (T, error) { return item.fn(v), nil })
		t.Logf("%s: %+v", item.name, report)
		require(t, report.Rows == item.rows && report.ErrorRows == 0 && report.XRows == item.x && report.Worst <= 0, report)
	}
}
func TestReplayF64(t *testing.T) { replayUniform[float64](t) }
func TestReplayF32(t *testing.T) { replayUniform[float32](t) }
func belowAt(v string, a []string) ([]uint64, error) {
	r, index := seeded(v)
	var last uint64
	var err error
	for i := 0; i <= index; i++ {
		last, err = UniformBelow(integer(a[0]), r)
		if err != nil {
			return nil, err
		}
	}
	return []uint64{last}, nil
}

func TestReplayIntegers(t *testing.T) {
	below := replayInts(t, "uniform_below", belowAt)
	t.Logf("below: %+v", below)
	shuffled := replayInts(t, "shuffle", func(v string, a []string) ([]uint64, error) {
		r, _ := seeded(v)
		items := make([]uint64, indexNumber(a[0]))
		for i := range items {
			items[i] = uint64(i)
		}
		return items, Shuffle(items, r)
	})
	t.Logf("shuffle: %+v", shuffled)
	require(t, below.Rows == 101 && below.ErrorRows == 1 && shuffled.Rows == 18 && shuffled.ErrorRows == 0, below, shuffled)
}

func TestRandomSourceMatchesOracle(t *testing.T) {
	report := replayInts(t, "splitmix64", func(v string, _ []string) ([]uint64, error) {
		r, _ := seeded(v)
		return []uint64{r.NextU64(), r.NextU64(), r.NextU64(), r.NextU64()}, nil
	})
	t.Logf("source: %+v", report)
	require(t, report.Rows == 3 && report.ErrorRows == 0, report)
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

func TestUniformBelowRangeBiasAndErrors(t *testing.T) {
	r := &splitMix64{9}
	counts := make([]int, 7)
	for range 70000 {
		v, err := UniformBelow(7, r)
		require(t, err == nil && v < 7, v, err)
		if v < uint64(len(counts)) {
			counts[v]++
		}
	}
	chi := 0.0
	for _, c := range counts {
		d := float64(c) - 10000
		chi += d * d / 10000
	}
	require(t, chi < 30, chi)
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
	seen := map[[3]int]int{}
	for range 60000 {
		v := [3]int{0, 1, 2}
		require(t, Shuffle(v[:], r) == nil, v)
		seen[v]++
	}
	require(t, len(seen) == 6, seen)
	for _, c := range seen {
		require(t, c > 9500 && c < 10500, seen)
	}
	source := &splitMix64{11}
	items := make([]int, 100)
	for i := range items {
		items[i] = i
	}
	require(t, Shuffle(items, source) == nil, items)
	slices.Sort(items)
	for i, v := range items {
		require(t, i == v, items)
	}
	count := &constantSource{word: ^uint64(0)}
	require(t, Shuffle(items, count) == nil && count.calls == 99, count)
	for _, v := range [][]int{nil, {1}} {
		require(t, Shuffle(v, count) == nil && count.calls == 99, source)
	}
}

func TestUniformExactConversionAndZeroSourceEnds(t *testing.T) {
	require(t, math.Float64bits(exactFromU64[float64]((1<<53)-1)) == math.Float64bits((1<<53)-1) && math.Float32bits(exactFromU64[float32]((1<<24)-1)) == math.Float32bits((1<<24)-1), "conversion")
	r := &constantSource{}
	require(t, math.Float64bits(UniformFine[float64](r)) == math.Float64bits(0x1p-1022) && r.calls == 17, r)
	r.calls = 0
	require(t, math.Float32bits(UniformFine[float32](r)) == math.Float32bits(0x1p-126) && r.calls == 3, r)
}

func TestFloatHelpers(t *testing.T) {
	for _, v := range []float64{abs(-2.0), floor(2.5), sqrt(4.0), exp(ln(2.0)), powf(4.0, 0.5), fromF64[float64](2)} {
		require(t, math.Abs(v-2) < 1e-15, v)
	}
	require(t, isNaN(math.NaN()) && !isFinite(math.Inf(1)) && isFinite(1.0) && isNaN(fmin(1.0, math.NaN())) && isNaN(fmax(1.0, math.NaN())), "flags")
	require(t, fmin(math.NaN(), 2.0) > 1 && fmax(math.NaN(), 2.0) > 1 && math.Abs(exp_m1(0.0)+ln_1p(0.0)+sin(0.0)+tan(0.0)+cos(0.0)-1) < 1e-15, "wrappers")
	sig, e := decompose(-0.75)
	require(t, sig == 3<<51 && e == -53, sig, e)
	sig, e = decompose(float32(math.SmallestNonzeroFloat32))
	require(t, sig == 1 && e == -149, sig, e)
	for _, v := range []float64{0, math.Inf(1)} {
		sig, e = decompose(v)
		require(t, sig == 0 && e == 0, sig, e)
	}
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
