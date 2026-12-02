package sampling

import (
	"errors"
	"math"
	"slices"
	"testing"

	"github.com/ricemath/ricemath-sampling-rust/go/internal/fixture"
)

func requireNamed(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, err)
	}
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
		if report.Rows != tc.rows || report.ErrorRows != tc.errors || report.XRows != tc.rows-tc.errors {
			t.Fatal(report)
		}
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
			if n < 0 || n > math.MaxUint32 {
				t.Fatal("fixture k out of range")
			}
			err = JitteredGrid(uint32(n), d, out, r)
		} else {
			err = LatinHypercubeCentred(n, out, make([]uint32, n), r)
		}
		report.Rows++
		if row[3] != "-" {
			report.ErrorRows++
			requireNamed(t, err, row[3])
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(float64(out[i])-number(row[4])) > number(row[6])*float64(epsilon[T]())*number(row[5]) {
			t.Fatalf("%v: %v", row, out[i])
		}
	}
	t.Logf("%s: %+v", file, report)
	if report.Rows != 90 {
		t.Fatal(report)
	}
}

// Given generated rows, when all four designs run, then both precisions match the oracles.
func TestStratifiedLatinHypercubeLatinHypercubeCentredJitteredGridReplay(t *testing.T) {
	stratifiedReplay[float64](t)
	stratifiedReplay[float32](t)
}

func designProperties[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []int{1, 2, 7, 100} {
		a, b := make([]T, n), make([]T, n)
		if err := Stratified(a, &splitMix64{9}); err != nil {
			t.Fatal(err)
		}
		if err := Stratified(b, &splitMix64{9}); err != nil {
			t.Fatal(err)
		}
		for i, x := range a {
			if math.Float64bits(float64(x)) != math.Float64bits(float64(b[i])) || x < T(i)/T(n) || x >= T(i+1)/T(n) {
				t.Fatal("strata or repeatability")
			}
		}
		for _, centred := range []bool{false, true} {
			out := make([]T, n*3)
			p := make([]uint32, n)
			r := &splitMix64{9}
			var err error
			if centred {
				err = LatinHypercubeCentred(n, out, p, r)
			} else {
				err = LatinHypercube(n, out, p, r)
			}
			if err != nil {
				t.Fatal(err)
			}
			for j := range 3 {
				col := make([]T, n)
				for i := range n {
					col[i] = out[i*3+j]
				}
				slices.Sort(col)
				for i, x := range col {
					if x < T(i)/T(n) || x >= T(i+1)/T(n) {
						t.Fatal("Latin strata")
					}
					if centred && math.Float64bits(float64(x)) != math.Float64bits(float64((T(i)*2+1)/(T(n)*2))) {
						t.Fatal("midpoint")
					}
				}
			}
		}
	}
	gridProperties[T](t)
}

func gridProperties[T Float](t *testing.T) {
	t.Helper()
	out := make([]T, 18)
	if err := JitteredGrid(3, 2, out, &splitMix64{11}); err != nil {
		t.Fatal(err)
	}
	for p := range 9 {
		for j, digit := range []int{p / 3, p % 3} {
			if out[p*2+j] < T(digit)/3 || out[p*2+j] >= T(digit+1)/3 {
				t.Fatal("grid cell")
			}
		}
	}
}

// Given seeded designs, when generated twice, then strata, midpoints, grid cells and bits agree.
func TestStratifiedLatinHypercubeCentredAndGridProperties(t *testing.T) {
	designProperties[float64](t)
	designProperties[float32](t)
	out := make([]float32, 1<<20)
	if err := Stratified(out, &splitMix64{5}); err != nil {
		t.Fatal(err)
	}
	for _, x := range out {
		if x < 0 || x >= 1 {
			t.Fatal("support")
		}
	}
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
	if r.words != 0 {
		t.Fatal("invalid input drew words")
	}
}
