package sampling

import (
	"fmt"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sampling-rust/go/internal/fixture"
)

// Deprecated fixture alias; preserve the generated keys.
const deprecatedCenteredName = "latin_hypercube_centred" //nolint:misspell // deprecated alias fixture key

func requireSampling(t *testing.T, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

// Given generated fixtures, when all four designs run, then both precisions match O and X.
func stratifiedReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		file string
		rows int
		grid bool
	}{
		{choose(is32[T](), "values_f32.tsv", "values.tsv"), 78, false},
		{"../data/" + choose(is32[T](), "stratified_grid_f32.tsv", "stratified_grid.tsv"), 213, true},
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
			case "latin_hypercube_centered", "latin_hypercube_centered_f32", deprecatedCenteredName, deprecatedCenteredName + "_f32":
				if strings.HasPrefix(row[0], deprecatedCenteredName) {
					err = LatinHypercubeCentred(n, out, make([]uint32, n), r)
				} else {
					err = LatinHypercubeCentered(n, out, make([]uint32, n), r)
				}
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
				if strings.HasPrefix(row[0], "latin_hypercube_c") {
					want := fromF64[T](number(row[4]))
					requireSampling(t, math.Float64bits(float64(out[i])) == math.Float64bits(float64(want)), row, out[i])
				}
			}
		}
		t.Logf("%s: %+v", tc.file, report)
		requireSampling(t, report.Rows == tc.rows && report.ErrorRows == choose(tc.grid, 5, 3), report)
	}
}

func TestStratifiedLatinHypercubeLatinHypercubeCentredJitteredGridReplay(t *testing.T) {
	stratifiedReplay[float64](t)
	stratifiedReplay[float32](t)
}

// Given empty output, when Stratified runs, then errors.As names out without drawing.
func TestStratifiedInvalidArguments(t *testing.T) {
	r := &bernoulliSource{source: &splitMix64{}}
	requireSampling(t, errorMatches("InvalidInput:out", Stratified[float64](nil, r)), "expected out error")
	requireSampling(t, r.words == 0, "invalid input drew words")
}

// Given either precision and valid or invalid shapes, when either spelling runs,
// then output bits, permutation, errors and consumed words agree.
func centeredAliases[T Float](t *testing.T) {
	for _, shape := range [][2]int{{1, 1}, {7, 21}, {0, 0}, {3, 2}} {
		n, count := shape[0], shape[1]
		a, b := make([]T, count), make([]T, count)
		pa, pb := make([]uint32, n), make([]uint32, n)
		ra, rb := &splitMix64{}, &splitMix64{}
		ea := LatinHypercubeCentered(n, a, pa, ra)
		eb := LatinHypercubeCentred(n, b, pb, rb)
		requireSampling(t, fmt.Sprint(ea) == fmt.Sprint(eb) && ra.state == rb.state, shape, ea, eb)
		for i := range a {
			requireSampling(t, math.Float64bits(float64(a[i])) == math.Float64bits(float64(b[i])), shape, i)
		}
		for i := range pa {
			requireSampling(t, pa[i] == pb[i], shape, i)
		}
	}
}

func TestLatinHypercubeCenteredAliases(t *testing.T) {
	centeredAliases[float64](t)
	centeredAliases[float32](t)
}

// Given public documentation, when consumers find the legacy name, then it is deprecated.
func TestLatinHypercubeCenteredDocumentation(t *testing.T) {
	source, err := os.ReadFile("stratified.go")
	requireSampling(t, err == nil, err)
	requireSampling(t, strings.Contains(string(source), "Deprecated: Use LatinHypercubeCentered instead."), "missing Go deprecation marker")
	guide, err := os.ReadFile("../docs/go.md")
	requireSampling(t, err == nil, err)
	requireSampling(t, strings.Contains(string(guide), "`LatinHypercubeCentred[T]` is a deprecated forwarding alias"), "missing guide alias")
}
