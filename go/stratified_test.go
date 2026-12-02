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
	requireSampling(t, !(!errors.As(err, &e) || e.Name != name), "want InvalidInput:%s, got %v", name, err)
}

func stratifiedReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		rows, errors int
	}{{"stratified", 16, 1}, {"latin_hypercube", 62, 2}} {
		report := replay[T](t.Errorf, tc.name, func(v string, a []T) (T, error) {
			r, i := seeded(v)
			n := int(a[0])
			d := 1
			if tc.name == "latin_hypercube" {
				d = int(a[1])
			}
			out := make([]T, n*d)
			var err error
			if tc.name == "stratified" {
				err = Stratified(out, r)
			} else {
				err = LatinHypercube(n, out, make([]uint32, n), r)
			}
			if err != nil {
				return 0, err
			}
			return out[i], nil
		})
		t.Logf("%s f%d: %+v", tc.name, digits[T](), report)
		requireSampling(t, !(report.Rows != tc.rows || report.ErrorRows != tc.errors || report.XRows != tc.rows-tc.errors), report)
	}
	file := choose(is32[T](), "stratified_grid_f32.tsv", "stratified_grid.tsv")
	report := replayReport{}
	for _, row := range must(fixture.Read("../tests/data/" + file)).Rows {
		a := parseList(row[2], indexNumber)
		r, i := seeded(row[1])
		n, d := a[0], a[1]
		count := n * d
		if row[0] == "jittered_grid" {
			count = d
			for range d {
				count *= n
			}
		}
		out := make([]T, count)
		var err error
		if row[0] == "jittered_grid" {
			err = JitteredGrid(uint32(n&math.MaxUint32), d, out, r)
		} else {
			err = LatinHypercubeCentred(n, out, make([]uint32, n), r)
		}
		report.Rows++
		if row[3] != "-" {
			report.ErrorRows++
			requireNamed(t, err, row[3])
			continue
		}
		requireSampling(t, !(err != nil), err)
		requireSampling(t, !(math.Abs(float64(out[i])-number(row[4])) > number(row[6])*float64(epsilon[T]())*number(row[5])), "%v: %v", row, out[i])
	}
	t.Logf("%s: %+v", file, report)
	requireSampling(t, !(report.Rows != 90), report)
}

// Given generated rows, when all four designs run, then both precisions match the oracles.
func TestStratifiedLatinHypercubeLatinHypercubeCentredJitteredGridReplay(t *testing.T) {
	stratifiedReplay[float64](t)
	stratifiedReplay[float32](t)
}

// Given invalid dimensions, when checked, then Rust argument names and order precede draws.
func TestStratifiedLatinHypercubeJitteredGridInvalidArguments(t *testing.T) {
	r := &bernoulliSource{source: &splitMix64{}}
	requireNamed(t, Stratified[float64](nil, r), "out")
	for _, f := range []func(int, []float64, []uint32, RandomSource) error{LatinHypercube[float64], LatinHypercubeCentred[float64]} {
		for _, tc := range []struct {
			n, out, perm int
			name         string
		}{{0, 0, 0, "n"}, {-1, 0, 0, "n"}, {1 << 32, 0, 0, "n"}, {2, 1, 0, "out"}, {2, 3, 0, "out"}, {2, 2, 1, "perm"}} {
			requireNamed(t, f(tc.n, make([]float64, tc.out), make([]uint32, tc.perm), r), tc.name)
		}
	}
	for _, tc := range []struct {
		k    uint32
		d    int
		name string
	}{{0, 0, "k"}, {1, 0, "d"}, {1, -1, "d"}, {2, 32, "d"}, {2, 2, "out"}, {1, int(^uint(0) >> 1), "out"}} {
		requireNamed(t, JitteredGrid[float64](tc.k, tc.d, nil, r), tc.name)
	}
	requireSampling(t, !(r.words != 0), "invalid input drew words")
}
