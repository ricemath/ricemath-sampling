package sampling

import (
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
		requireSampling(t, report.Rows == tc.rows && report.ErrorRows == tc.errors, report)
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
			if row[0] == "reservoir_skip_start" {
				_, err = ReservoirSkipStart[T](k, r)
			} else {
				w := T(number(a[1]))
				_, _, err = ReservoirSkipNext(k, &w, r)
			}
			report.ErrorRows++
			requireNamed(t, err, row[3])
			continue
		}
		w, err := ReservoirSkipStart[T](k, r)
		requireSampling(t, err == nil, err)
		var skip, slot uint64
		for range index {
			skip, slot, err = ReservoirSkipNext(k, &w, r)
			requireSampling(t, err == nil, err)
		}
		oracle := math.Float64frombits(integer(row[6]))
		requireSampling(t, !(skip != integer(row[4]) || slot != integer(row[5]) || math.Abs(float64(w)-oracle) > number(row[7])*float64(epsilon[T]())*math.Abs(oracle) || r.NextU64() != integer(row[8])), "%v: %d %d %v", row, skip, slot, w)
	}
	t.Logf("reservoir_skip f%d: %+v", digits[T](), report)
	requireSampling(t, report.Rows == 222 && report.ErrorRows == 6, report)
}

// Given Algorithm L rows, when start and next replay, then skips, slots, weights and next words match.
func TestReservoirSkipStartReservoirSkipNextReplay(t *testing.T) {
	skipReplay[float64](t)
	skipReplay[float32](t)
}
