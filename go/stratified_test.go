package sampling

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-sampling-rust/go/internal/fixture"
)

func requireSampling(t *testing.T, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

func requireNamed(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	requireSampling(t, errors.As(err, &e) && e.Name == name, "want InvalidInput", name, err)
}

// Given generated fixtures, when all four designs run, then both precisions match O and X.
func stratifiedReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		file string
		rows int
		grid bool
	}{
		{choose(is32[T](), "values_f32.tsv", "values.tsv"), 78, false},
		{"../data/" + choose(is32[T](), "stratified_grid_f32.tsv", "stratified_grid.tsv"), 90, true},
	} {
		report := replayReport{}
		for _, row := range must(fixture.Read("../tests/fixtures/" + tc.file)).Rows {
			if row[0] != "stratified" && row[0] != "latin_hypercube" && !tc.grid {
				continue
			}
			a := parseList(row[2], func(s string) int { return int(number(s)) })
			r, i := seeded(row[1])
			n, d := a[0], 1
			if len(a) > 1 {
				d = a[1]
			}
			count := n * d
			if row[0] == "jittered_grid" {
				count = d
				for range d {
					count *= n
				}
			}
			out := make([]T, count)
			var err error
			switch row[0] {
			case "stratified":
				err = Stratified(out, r)
			case "latin_hypercube":
				err = LatinHypercube(n, out, make([]uint32, n), r)
			case "latin_hypercube_centred":
				err = LatinHypercubeCentred(n, out, make([]uint32, n), r)
			case "jittered_grid":
				err = JitteredGrid(uint32(n&math.MaxUint32), d, out, r)
			}
			report.Rows++
			if row[3] != "-" {
				report.ErrorRows++
				requireSampling(t, errorMatches(choose(tc.grid, "InvalidInput:", "")+row[3], err), row, err)
			} else {
				requireSampling(t, err == nil, row, err)
				if tc.grid {
					row = []string{row[0], row[1], row[2], row[3], row[4], "-", row[5], row[6], "-"}
				}
				requireSampling(t, checkFloat(out[i], row, &report), row, out[i])
			}
		}
		t.Logf("%s: %+v", tc.file, report)
		requireSampling(t, report.Rows == tc.rows && report.ErrorRows == choose(tc.grid, 7, 3), report)
	}
}
func TestStratifiedLatinHypercubeLatinHypercubeCentredJitteredGridReplay(t *testing.T) {
	stratifiedReplay[float64](t)
	stratifiedReplay[float32](t)
}

// Given empty output, when Stratified runs, then errors.As names out without drawing.
func TestStratifiedInvalidArguments(t *testing.T) {
	r := &bernoulliSource{source: &splitMix64{}}
	requireNamed(t, Stratified[float64](nil, r), "out")
	requireSampling(t, r.words == 0, "invalid input drew words")
}
