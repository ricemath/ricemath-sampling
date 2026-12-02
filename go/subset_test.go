package sampling

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

// Given exact integer fixtures, when subsets and reservoirs run, then results and errors match.
func TestChooseSortedReservoirOfferReplay(t *testing.T) {
	for _, tc := range []struct {
		name         string
		rows, errors int
	}{{"choose_sorted", 15, 1}, {"reservoir_offer", 11, 1}} {
		report := replayInts(t.Errorf, tc.name, func(v string, a []string) ([]uint64, error) {
			r, _ := seeded(v)
			n, k := integer(a[0]), indexNumber(a[1])
			out := make([]uint64, k)
			if tc.name == "choose_sorted" {
				return out, ChooseSorted(n, out, r)
			}
			var seen uint64
			for item := uint64(0); item < n; item++ {
				if err := ReservoirOffer(out, &seen, item, r); err != nil {
					return nil, err
				}
			}
			return out[:min(n, uint64(len(out)))], nil
		})
		t.Logf("%s: %+v", tc.name, report)
		if report.Rows != tc.rows || report.ErrorRows != tc.errors {
			t.Fatal(report)
		}
	}
}

// Given uniform seeds, when sampling subsets and streams, then support and frequencies match Rust bounds.
func TestChooseSortedReservoirOfferSupportAndFrequencies(t *testing.T) {
	for _, tc := range []struct {
		n uint64
		k int
	}{{10, 7}, {math.MaxUint64, 8}, {5, 5}} {
		out := make([]uint64, tc.k)
		if err := ChooseSorted(tc.n, out, &splitMix64{7}); err != nil {
			t.Fatal(err)
		}
		for i, x := range out {
			if x >= tc.n || (i > 0 && out[i-1] >= x) {
				t.Fatal(out)
			}
		}
	}
	var subsets, reservoir [10]int
	for seed := uint64(0); seed < 50000; seed++ {
		out := make([]uint64, 2)
		if err := ChooseSorted(5, out, &splitMix64{seed}); err != nil {
			t.Fatal(err)
		}
		a := out[0]
		subsets[a*5-a*(a+1)/2+out[1]-a-1]++
		items := make([]uint64, 3)
		var seen uint64
		r := &splitMix64{seed}
		for item := uint64(0); item < 10; item++ {
			if err := ReservoirOffer(items, &seen, item, r); err != nil {
				t.Fatal(err)
			}
		}
		for _, item := range items {
			reservoir[item]++
		}
	}
	for i := range 10 {
		if subsets[i] < 4646 || subsets[i] > 5354 || reservoir[i] < 14500 || reservoir[i] > 15500 {
			t.Fatal(subsets, reservoir)
		}
	}
}

func skipReplay[T Float](t *testing.T) {
	t.Helper()
	report := replayReport{}
	for _, line := range strings.Split(string(must(os.ReadFile("../tests/data/reservoir_skip.tsv"))), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		row := strings.Split(line, "\t")
		if row[3] == "-" && strings.HasPrefix(row[1], "f32/") != is32[T]() {
			continue
		}
		report.Rows++
		r, index := seeded(row[1])
		a := parseList(row[2], func(s string) string { return s })
		k := integer(a[0])
		if row[3] != "-" {
			var err error
			before := r.state
			if row[0] == "reservoir_skip_start" {
				_, err = ReservoirSkipStart[T](k, r)
			} else {
				w := T(number(a[1]))
				bits := math.Float64bits(float64(w))
				_, _, err = ReservoirSkipNext(k, &w, r)
				if math.Float64bits(float64(w)) != bits {
					t.Fatal("invalid skip changed weight")
				}
			}
			if r.state != before {
				t.Fatal("invalid skip drew words")
			}
			report.ErrorRows++
			requireNamed(t, err, row[3])
			continue
		}
		w, err := ReservoirSkipStart[T](k, r)
		if err != nil {
			t.Fatal(err)
		}
		var skip, slot uint64
		for range index {
			skip, slot, err = ReservoirSkipNext(k, &w, r)
			if err != nil {
				t.Fatal(err)
			}
		}
		oracle := math.Float64frombits(integer(row[6]))
		if skip != integer(row[4]) || slot != integer(row[5]) || math.Abs(float64(w)-oracle) > number(row[7])*float64(epsilon[T]())*math.Abs(oracle) || r.NextU64() != integer(row[8]) {
			t.Fatalf("%v: %d %d %v", row, skip, slot, w)
		}
	}
	t.Logf("reservoir_skip f%d: %+v", digits[T](), report)
	if report.Rows != 222 || report.ErrorRows != 6 {
		t.Fatal(report)
	}
}

// Given Algorithm L rows, when start and next replay, then skips, slots, weights and next words match.
func TestReservoirSkipStartReservoirSkipNextReplay(t *testing.T) {
	skipReplay[float64](t)
	skipReplay[float32](t)
}

// Given invalid or exhausted offers, when called, then state is unchanged and no invalid draw occurs.
func TestChooseSortedReservoirOfferReservoirSkipNextErrors(t *testing.T) {
	r := &bernoulliSource{source: &splitMix64{}}
	items := []uint64{7}
	seen := uint64(math.MaxUint64)
	requireNamed(t, ChooseSorted(0, items, r), "out")
	requireNamed(t, ReservoirOffer(nil, &seen, 1, r), "items")
	requireNamed(t, ReservoirOffer(items, &seen, 1, r), "seen")
	if err := ChooseSorted(0, nil, r); err != nil {
		t.Fatal(err)
	}
	if r.words != 0 || items[0] != 7 || seen != math.MaxUint64 {
		t.Fatal("error changed state")
	}
	w := 0.5
	zero := &fixedSource{word: 0}
	_, _, err := ReservoirSkipNext(3, &w, zero)
	if !errors.Is(err, ErrNoConvergence) || math.Float64bits(w) != math.Float64bits(0.5) {
		t.Fatal(err, w)
	}
	w = math.SmallestNonzeroFloat64
	_, _, err = ReservoirSkipNext(1, &w, &fixedSource{word: 1})
	if !errors.Is(err, ErrNoValue) || math.Float64bits(w) != math.Float64bits(math.SmallestNonzeroFloat64) {
		t.Fatal(err, w)
	}
}

type fixedSource struct{ word uint64 }

func (r *fixedSource) NextU64() uint64 { return r.word }

// Given a rejecting source, when exact integer draws fail, then caller state stays unchanged.
func TestChooseSortedReservoirOfferLatinHypercubeRejection(t *testing.T) {
	zero := &fixedSource{}
	out := []uint64{7}
	seen := uint64(2)
	if err := ChooseSorted(3, out, zero); !errors.Is(err, ErrNoConvergence) {
		t.Fatal(err)
	}
	if err := ReservoirOffer(out, &seen, 9, zero); !errors.Is(err, ErrNoConvergence) {
		t.Fatal(err)
	}
	if out[0] != 7 || seen != 2 {
		t.Fatal(out, seen)
	}
	for _, f := range []func(int, []float64, []uint32, RandomSource) error{LatinHypercube[float64], LatinHypercubeCentred[float64]} {
		if err := f(3, make([]float64, 3), make([]uint32, 3), zero); !errors.Is(err, ErrNoConvergence) {
			t.Fatal(err)
		}
	}
}
