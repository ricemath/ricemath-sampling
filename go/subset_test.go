package sampling

import "testing"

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

// Given an Algorithm L state, when advanced, then skips and slots are valid and errors name inputs.
func TestReservoirSkipStartReservoirSkipNext(t *testing.T) {
	r := &splitMix64{1}
	w, err := ReservoirSkipStart[float64](3, r)
	requireSampling(t, err == nil && w > 0 && w < 1, w, err)
	previous := w
	_, slot, err := ReservoirSkipNext(3, &w, r)
	requireSampling(t, err == nil && slot < 3 && w > 0 && w < previous, slot, w, err)
	_, err = ReservoirSkipStart[float64](0, r)
	requireSampling(t, errorMatches("InvalidInput:k", err), err)
	w = 0
	_, _, err = ReservoirSkipNext(3, &w, r)
	requireSampling(t, errorMatches("InvalidInput:w", err), err)
}
