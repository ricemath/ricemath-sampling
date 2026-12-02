package sampling

import (
	"errors"
	"math"
	"os"
	"slices"
	"strings"
	"testing"
)

type alarmSource struct{}

func (alarmSource) NextU64() uint64 { panic("unexpected draw") }

type bernoulliSource struct {
	source RandomSource
	words  int
}

func (r *bernoulliSource) NextU64() uint64 { r.words++; return r.source.NextU64() }

func discreteSample[T Float](name string, a []string, r RandomSource) (uint64, error) {
	switch name {
	case "poisson":
		return Poisson(T(number(a[0])), r)
	case "binomial":
		return Binomial(integer(a[0]), T(number(a[1])), r)
	case "geometric":
		return Geometric(T(number(a[0])), r)
	case "hypergeometric":
		return Hypergeometric(integer(a[0]), integer(a[1]), integer(a[2]), r)
	}
	var hit bool
	var err error
	if name == "bernoulli_ratio" {
		hit, err = BernoulliRatio(integer(a[0]), integer(a[1]), r)
	} else {
		hit, err = Bernoulli(T(number(a[0])), r)
	}
	return choose(hit, uint64(1), uint64(0)), err
}

func discreteVariant(v, name string, a []string, r RandomSource) (uint64, error) {
	if strings.HasPrefix(v, "f32/") {
		return discreteSample[float32](name, a, r)
	}
	return discreteSample[float64](name, a, r)
}

// Given integer oracle rows, when replayed, then counts and error arguments match.
func TestBernoulliBernoulliRatioGeometricReplayIntegers(t *testing.T) {
	for _, tc := range []struct {
		name         string
		rows, errors int
	}{{"bernoulli", 126, 6}, {"bernoulli_ratio", 20, 2}, {"geometric", 98, 8}} {
		report := replayInts(t.Errorf, tc.name, func(v string, a []string) ([]uint64, error) {
			x, err := sampleAt(v, func(r RandomSource) (uint64, error) { return discreteVariant(v, tc.name, a, r) })
			return []uint64{x}, err
		})
		t.Logf("%s: %+v", tc.name, report)
		if report.Rows != tc.rows || report.ErrorRows != tc.errors {
			t.Fatal(report)
		}
	}
}

func multinomialRow[T Float](row []string, out []uint64, r RandomSource) error {
	weights := []T{}
	if row[3] != "" {
		weights = floatList[T](row[3])
	}
	return Multinomial(integer(row[2]), weights, out, r)
}

// Given generated data, when replayed, then values, errors and draw counts match Rust.
func TestPoissonBinomialHypergeometricMultinomialReplay(t *testing.T) {
	for _, tc := range []struct {
		file string
		rows int
	}{{"hypergeometric", 360}, {"poisson_binomial", 572}, {"multinomial", 128}} {
		report := replayReport{}
		for _, line := range strings.Split(string(must(os.ReadFile("../tests/data/"+tc.file+".tsv"))), "\n") {
			if line == "" || strings.HasPrefix(line, "#") {
				continue
			}
			row := strings.Split(line, "\t")
			source, index := seeded(row[1])
			r := &bernoulliSource{source: source}
			var err error
			var got, want []uint64
			errorColumn := 3
			if tc.file == "multinomial" {
				errorColumn = 5
				got = make([]uint64, indexNumber(row[4]))
				for i := range got {
					got[i] = math.MaxUint64
				}
				if strings.HasPrefix(row[1], "f32/") {
					err = multinomialRow[float32](row, got, r)
				} else {
					err = multinomialRow[float64](row, got, r)
				}
				want = parseList(row[6], integer)
				if row[5] != "-" {
					want = slices.Repeat([]uint64{math.MaxUint64}, len(got))
				}
				if r.words != indexNumber(row[7]) {
					t.Fatalf("%v: words %d", row, r.words)
				}
			} else {
				rounds := 1
				if tc.file == "hypergeometric" {
					rounds += index
				}
				var x uint64
				for range rounds {
					x, err = discreteVariant(row[1], row[0], strings.Split(row[2], ","), r)
				}
				got = []uint64{x}
				if row[3] == "-" {
					want = []uint64{integer(row[4])}
				}
			}
			report.Rows++
			if row[errorColumn] != "-" {
				report.ErrorRows++
				if !errorMatches(row[errorColumn], err) || r.words != 0 {
					t.Fatalf("%v: %v, words %d", row, err, r.words)
				}
			} else if err != nil || !slices.Equal(got, want) {
				t.Fatalf("%v: %v, %v", row, got, err)
			}
			if tc.file == "multinomial" && !slices.Equal(got, want) {
				t.Fatalf("%v: output %v", row, got)
			}
		}
		t.Logf("%s: %+v", tc.file, report)
		if report.Rows != tc.rows {
			t.Fatal(report)
		}
	}
}

func poissonChecks[T Float](t *testing.T) {
	for _, mean := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -1, scalePow2(T(1), digits[T]())} {
		_, err := Poisson(mean, alarmSource{})
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "mean" {
			t.Fatal(err)
		}
	}
	for _, p := range []T{0, T(math.Copysign(0, -1)), 1} {
		if must(Bernoulli(p, alarmSource{})) != (p == 1) {
			t.Fatal(p)
		}
	}
	if must(Poisson(T(0), alarmSource{})) != 0 || must(Geometric(T(1), alarmSource{})) != 0 || must(Binomial(100, T(1), alarmSource{})) != 100 || must(Binomial(100, T(0), alarmSource{})) != 0 {
		t.Fatal("endpoint")
	}
}

func TestPoissonBernoulliBinomialGeometricChecksAndMultinomialErrors(t *testing.T) {
	poissonChecks[float32](t)
	poissonChecks[float64](t)
	for _, err := range []error{
		func() error { _, e := Hypergeometric(3, 1, 1, &constantSource{}); return e }(),
		func() error { _, e := Poisson(16.0, &constantSource{word: math.MaxUint64}); return e }(),
		Multinomial(100, []float64{1, 1}, make([]uint64, 2), &constantSource{word: math.MaxUint64}),
	} {
		if !errors.Is(err, ErrNoConvergence) {
			t.Fatal(err)
		}
	}
	_, err := Geometric(math.SmallestNonzeroFloat64, &splitMix64{5})
	if !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
