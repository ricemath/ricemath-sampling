package sampling

import (
	"errors"
	"math"
	"slices"
	"strings"
	"testing"
)

type constantSource struct {
	word  uint64
	calls int
}

func (r *constantSource) NextU64() uint64        { r.calls++; return r.word }
func openAt[T Float](v string, _ []T) (T, error) { return UniformOpen[T](integer(v[1:])), nil }
func fineAt[T Float](v string, _ []T) (T, error) {
	r, index := seeded(v)
	var last T
	for i := 0; i <= index; i++ {
		last = UniformFine[T](r)
	}
	return last, nil
}

func replayUniform[T Float](t *testing.T) {
	t.Helper()
	for _, item := range []struct {
		name    string
		fn      func(string, []T) (T, error)
		rows, x int
	}{{"uniform_open", openAt[T], 12, 0}, {"uniform_fine", fineAt[T], 29, 29}} {
		report := replay(t, item.name, item.fn)
		t.Logf("%s: %+v", item.name, report)
		if report.Rows != item.rows || report.ErrorRows != 0 || report.XRows != item.x || report.Worst > 0 {
			t.Errorf("bad report: %+v", report)
		}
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
		items := make([]uint64, int(integer(a[0])))
		for i := range items {
			items[i] = uint64(i)
		}
		return items, Shuffle(items, r)
	})
	t.Logf("shuffle: %+v", shuffled)
	if below.Rows != 101 || below.ErrorRows != 1 || shuffled.Rows != 18 || shuffled.ErrorRows != 0 {
		t.Fatal("bad integer reports")
	}
}

func TestRandomSourceMatchesOracle(t *testing.T) {
	report := replayInts(t, "splitmix64", func(v string, _ []string) ([]uint64, error) {
		r, _ := seeded(v)
		return []uint64{r.NextU64(), r.NextU64(), r.NextU64(), r.NextU64()}, nil
	})
	t.Logf("source: %+v", report)
	if report.Rows != 3 || report.ErrorRows != 0 {
		t.Fatal(report)
	}
}

func TestUniformOpenEndsAndSymmetry(t *testing.T) {
	if math.Float64bits(UniformOpen[float64](0)) != math.Float64bits(0x1p-53) || math.Float64bits(UniformOpen[float64](^uint64(0))) != math.Float64bits(1-0x1p-53) || math.Float32bits(UniformOpen[float32](0)) != math.Float32bits(0x1p-24) || math.Float32bits(UniformOpen[float32](^uint64(0))) != math.Float32bits(1-0x1p-24) {
		t.Fatal("endpoints")
	}
	r := &splitMix64{11}
	for range 1000 {
		b := r.NextU64()
		if math.Float64bits(UniformOpen[float64](b)+UniformOpen[float64](^b)) != math.Float64bits(1) {
			t.Fatal("symmetry")
		}
	}
}

func TestUniformFineRangeAndBinades(t *testing.T) {
	r := &splitMix64{5}
	counts := [4]int{}
	sum := 0.0
	for range 40000 {
		u := UniformFine[float64](r)
		if !(u > 0 && u < 1) {
			t.Fatal(u)
		}
		sum += u
		z := int(math.Floor(-math.Log2(u)))
		if z < 4 {
			counts[z]++
		}
	}
	for k, c := range counts {
		p := math.Ldexp(1, -k-1)
		if math.Abs(float64(c)-40000*p) >= 5*math.Sqrt(40000*p*(1-p)) {
			t.Fatal(counts)
		}
	}
	if math.Abs(sum/40000-0.5) >= 0.01 {
		t.Fatal(sum)
	}
}

func TestUniformBelowRangeBiasAndErrors(t *testing.T) {
	r := &splitMix64{9}
	counts := [7]int{}
	for range 70000 {
		v, err := UniformBelow(7, r)
		if err != nil || v >= 7 {
			t.Fatal(v, err)
		}
		counts[v]++
	}
	chi := 0.0
	for _, c := range counts {
		d := float64(c) - 10000
		chi += d * d / 10000
	}
	if chi >= 30 {
		t.Fatal(chi)
	}
	zero := &constantSource{}
	_, err := UniformBelow(0, zero)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "n" || zero.calls != 0 {
		t.Fatal(err, zero)
	}
	_, err = UniformBelow(3, zero)
	if !errors.Is(err, ErrNoConvergence) || zero.calls != BelowRoundLimit {
		t.Fatal(err, zero)
	}
	v, err := UniformBelow(1, zero)
	if err != nil || v != 0 || zero.calls != BelowRoundLimit+1 {
		t.Fatal(v, err, zero)
	}
}

func TestShuffleUniformPermutation(t *testing.T) {
	r := &splitMix64{1}
	seen := map[[3]int]int{}
	for range 60000 {
		v := [3]int{0, 1, 2}
		if err := Shuffle(v[:], r); err != nil {
			t.Fatal(err)
		}
		seen[v]++
	}
	if len(seen) != 6 {
		t.Fatal(seen)
	}
	for _, c := range seen {
		if c < 9501 || c > 10499 {
			t.Fatal(seen)
		}
	}
	source := &constantSource{word: 1 << 63}
	items := make([]int, 100)
	for i := range items {
		items[i] = i
	}
	if err := Shuffle(items, source); err != nil {
		t.Fatal(err)
	}
	slices.Sort(items)
	for i, v := range items {
		if i != v {
			t.Fatal(items)
		}
	}
	if source.calls != 99 {
		t.Fatal(source.calls)
	}
	for _, v := range [][]int{nil, {1}} {
		if err := Shuffle(v, source); err != nil || source.calls != 99 {
			t.Fatal(err, source)
		}
	}
}

func TestUniformExactConversionAndZeroSourceEnds(t *testing.T) {
	if math.Float64bits(exactFromU64[float64]((1<<53)-1)) != math.Float64bits((1<<53)-1) || math.Float32bits(exactFromU64[float32]((1<<24)-1)) != math.Float32bits((1<<24)-1) {
		t.Fatal("conversion")
	}
	for _, single := range []bool{false, true} {
		r := &constantSource{}
		v := UniformFine[float64](r)
		want, calls := 0x1p-1022, 17
		if single {
			r.calls = 0
			v = float64(UniformFine[float32](r))
			want, calls = 0x1p-126, 3
		}
		if math.Float64bits(v) != math.Float64bits(want) || r.calls != calls {
			t.Fatal(v, r)
		}
	}
}

type replayFailure struct{ messages []string }

func (r *replayFailure) Errorf(format string, args ...any) { r.messages = append(r.messages, format) }
func TestReplayRejectsWrongValuesAndMissingRows(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		r := &replayFailure{}
		replay(r, "uniform_open", func(v string, a []float64) (float64, error) { o, _ := openAt(v, a); return o * factor, nil })
		if len(r.messages) != 1 || !strings.HasPrefix(r.messages[0], "failed rows") {
			t.Fatal(r)
		}
	}
	r := &replayFailure{}
	replay(r, "missing", openAt[float64])
	replayInts(r, "missing", belowAt)
	if len(r.messages) != 2 {
		t.Fatal(r)
	}
}
