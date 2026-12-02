package sampling

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

type alarmSource struct{}

func (alarmSource) NextU64() uint64 { panic("unexpected draw") }

type bernoulliSource struct {
	source RandomSource
	words  int
	word   uint64
}

func (r *bernoulliSource) NextU64() uint64 {
	r.words++
	if r.source != nil {
		return r.source.NextU64()
	}
	return r.word
}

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

// Given integer oracle rows, when replayed, then results and error arguments match exactly.
func TestBernoulliBernoulliRatioGeometricReplayIntegers(t *testing.T) {
	for _, tc := range []struct {
		name         string
		rows, errors int
	}{{"bernoulli", 126, 6}, {"bernoulli_ratio", 20, 2}, {"geometric", 98, 8}} {
		report := replayInts(t.Errorf, tc.name, func(v string, a []string) ([]uint64, error) {
			x, err := sampleAt(v, func(r RandomSource) (uint64, error) {
				if strings.HasPrefix(v, "f32/") {
					return discreteSample[float32](tc.name, a, r)
				}
				return discreteSample[float64](tc.name, a, r)
			})
			return []uint64{x}, err
		})
		t.Logf("%s: %+v", tc.name, report)
		if report.Rows != tc.rows || report.ErrorRows != tc.errors {
			t.Fatal(report)
		}
	}
}

func discreteRows(t *testing.T, file string) [][]string {
	t.Helper()
	var rows [][]string
	for _, line := range strings.Split(string(must(os.ReadFile(filepath.Clean("../tests/data/"+file+".tsv")))), "\n") {
		if line != "" && !strings.HasPrefix(line, "#") {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

func checkDiscrete(t *testing.T, row []string, got uint64, err error) {
	t.Helper()
	if row[3] != "-" {
		if !errorMatches(row[3], err) {
			t.Fatalf("%v: %v", row, err)
		}
	} else if err != nil || got != integer(row[4]) {
		t.Fatalf("%v: got %d, %v", row, got, err)
	}
}

// Given generated data, when replayed, then counts, endpoint draws and invalid inputs match Rust.
func TestPoissonBinomialHypergeometricReplayEveryRow(t *testing.T) {
	for _, file := range []string{"hypergeometric", "poisson_binomial"} {
		rows := discreteRows(t, file)
		errorRows := 0
		for _, row := range rows {
			a := strings.Split(row[2], ",")
			source, index := seeded(row[1])
			r := &bernoulliSource{source: source}
			var got uint64
			var err error
			rounds := 1
			if file == "hypergeometric" {
				rounds += index
			}
			for range rounds {
				if strings.HasPrefix(row[1], "f32/") {
					got, err = discreteSample[float32](row[0], a, r)
				} else {
					got, err = discreteSample[float64](row[0], a, r)
				}
			}
			checkDiscrete(t, row, got, err)
			noDraw := row[3] != "-"
			if noDraw {
				errorRows++
			}
			if file == "hypergeometric" && err == nil {
				n, k, d := integer(a[0]), integer(a[1]), integer(a[2])
				noDraw = k == 0 || k == n || d == 0 || d == n
			}
			if noDraw && r.words != 0 {
				t.Fatalf("%v drew %d", row, r.words)
			}
		}
		want := choose(file == "hypergeometric", 360, 572)
		if len(rows) != want {
			t.Fatalf("%s: %d rows, want %d", file, len(rows), want)
		}
		t.Logf("%s: rows=%d errors=%d", file, len(rows), errorRows)
	}
}

func multinomialReplay[T Float](t *testing.T) {
	rows, errs := 0, 0
	for _, row := range discreteRows(t, "multinomial") {
		if strings.HasPrefix(row[1], "f32/") != is32[T]() {
			continue
		}
		weights := []T{}
		if row[3] != "" {
			weights = floatList[T](row[3])
		}
		out := make([]uint64, indexNumber(row[4]))
		for i := range out {
			out[i] = math.MaxUint64
		}
		source, _ := seeded(row[1])
		r := &bernoulliSource{source: source}
		err := Multinomial(integer(row[2]), weights, out, r)
		if r.words != indexNumber(row[7]) {
			t.Fatalf("%v: words %d", row, r.words)
		}
		if row[5] != "-" {
			errs++
			if !errorMatches(row[5], err) {
				t.Fatalf("%v: %v", row, err)
			}
			for _, v := range out {
				if v != math.MaxUint64 {
					t.Fatal("invalid input wrote output")
				}
			}
		} else if err != nil || !slices.Equal(out, parseList(row[6], integer)) {
			t.Fatalf("%v: %v, %v", row, out, err)
		}
		rows++
	}
	t.Logf("multinomial f32=%v: rows=%d errors=%d", is32[T](), rows, errs)
	if rows != 64 {
		t.Fatalf("rows %d", rows)
	}
}

func TestMultinomialReplay(t *testing.T) {
	multinomialReplay[float32](t)
	multinomialReplay[float64](t)
}

func discreteNamed(t *testing.T, err error, name string) {
	t.Helper()
	var got *InvalidInputError
	if !errors.As(err, &got) || got.Name != name {
		t.Fatalf("want InvalidInput %s, got %v", name, err)
	}
}

func discreteChecks[T Float](t *testing.T) {
	alarm := alarmSource{}
	for _, p := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -0.5, 1.5} {
		_, err := Bernoulli(p, alarm)
		discreteNamed(t, err, "p")
		_, err = Geometric(p, alarm)
		discreteNamed(t, err, "p")
		_, err = Binomial(0, p, alarm)
		discreteNamed(t, err, "p")
	}
	for _, mean := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -1, scalePow2(T(1), digits[T]())} {
		_, err := Poisson(mean, alarm)
		discreteNamed(t, err, "mean")
	}
	for _, p := range []T{0, T(math.Copysign(0, -1)), 1} {
		got, err := Bernoulli(p, alarm)
		if err != nil || got != (p == 1) {
			t.Fatal(got, err)
		}
	}
	if must(Geometric(T(1), alarm)) != 0 || must(Poisson(T(0), alarm)) != 0 || must(Binomial(100, T(0), alarm)) != 0 || must(Binomial(100, T(1), alarm)) != 100 || must(Binomial(0, T(0.3), alarm)) != 0 {
		t.Fatal("endpoint")
	}
	_, err := Geometric(T(0), alarm)
	discreteNamed(t, err, "p")
	_, err = Binomial(uint64(1)<<digits[T](), T(math.NaN()), alarm)
	discreteNamed(t, err, "n")
}

func TestBernoulliBinomialPoissonGeometricEndsDrawNoWordAndBadInputsNameTheArgument(t *testing.T) {
	discreteChecks[float32](t)
	discreteChecks[float64](t)
	for _, a := range [][2]uint64{{1, 0}, {5, 0}, {4, 3}} {
		_, err := BernoulliRatio(a[0], a[1], alarmSource{})
		discreteNamed(t, err, choose(a[1] == 0, "denominator", "numerator"))
	}
	for _, a := range [][3]uint64{{math.MaxUint64, 0, 0}, {1 << 32, 1, 1}, {1 << 32, (1 << 32) + 1, math.MaxUint64}, {1 << 32, 0, math.MaxUint64}} {
		_, err := Hypergeometric(a[0], a[1], a[2], alarmSource{})
		name := "population"
		if a[1] > a[0] {
			name = "successes"
		} else if a[2] > a[0] {
			name = "draws"
		}
		discreteNamed(t, err, name)
	}
	for _, tc := range []struct{ n, k, d, word, want uint64 }{{4, 2, 2, 1 << 62, 2}, {4, 2, 2, math.MaxUint64, 0}} {
		if must(Hypergeometric(tc.n, tc.k, tc.d, &bernoulliSource{word: tc.word})) != tc.want {
			t.Fatal(tc)
		}
	}
	for _, err := range []error{
		func() error { _, e := Hypergeometric(3, 1, 1, &bernoulliSource{}); return e }(),
		func() error { _, e := Poisson(16.0, &bernoulliSource{word: math.MaxUint64}); return e }(),
		Multinomial(100, []float64{1, 1}, make([]uint64, 2), &bernoulliSource{word: math.MaxUint64}),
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

func TestBernoulliFrequenciesStayWithinFiveDeviationsAndATinyProbabilityIsFalse(t *testing.T) {
	for i, p := range []float64{1.0 / 3, 1.0 / 3, float64(float32(0.9))} {
		r := &splitMix64{uint64(i + 1)}
		hits := 0
		for range 100000 {
			var hit bool
			switch i {
			case 1:
				hit = must(BernoulliRatio(1, 3, r))
			case 2:
				hit = must(Bernoulli(float32(p), r))
			default:
				hit = must(Bernoulli(p, r))
			}
			if hit {
				hits++
			}
		}
		if math.Abs(float64(hits)-100000*p) > 5*math.Sqrt(100000*p*(1-p)) {
			t.Fatal(hits, p)
		}
	}
	for seed := range uint64(1000) {
		if must(Bernoulli(0x1p-60, &splitMix64{seed})) {
			t.Fatal(seed)
		}
	}
}

func TestGeometricMeanIsNearThreeAndOneIsZero(t *testing.T) {
	r := &splitMix64{4}
	sum := uint64(0)
	for range 50000 {
		sum += must(Geometric(0.25, r))
	}
	if math.Abs(float64(sum)/50000-3) > 0.06 {
		t.Fatal(sum)
	}
}

func discreteMoments[T Float](t *testing.T) {
	for _, tc := range []struct {
		name                   string
		a                      []string
		mean, variance, fourth float64
	}{
		{"poisson", []string{"3"}, 3, 3, 30},
		{"poisson", []string{"100"}, 100, 100, 30100},
		{"binomial", []string{"16", "0.3"}, 4.8, 3.36, 32.9952},
		{"binomial", []string{"100", "0.3"}, 30, 21, 1317.54},
	} {
		first, second := &splitMix64{57}, &splitMix64{57}
		sum, squares := 0.0, 0.0
		for range 20000 {
			x := must(discreteSample[T](tc.name, tc.a, first))
			if x != must(discreteSample[T](tc.name, tc.a, second)) || (tc.name == "binomial" && x > integer(tc.a[0])) {
				t.Fatal("support/repeatability")
			}
			sum += float64(x)
			squares += math.Pow(float64(x)-tc.mean, 2)
		}
		checkDiscreteMoments(t, sum, squares, tc.mean, tc.variance, tc.fourth)
	}
}

func checkDiscreteMoments(t *testing.T, sum, squares, mean, variance, fourth float64) {
	t.Helper()
	gap := sum/20000 - mean
	estimated := squares/20000 - gap*gap
	if math.Abs(gap) >= 5*math.Sqrt(variance/20000) || math.Abs(estimated-variance) >= 5*math.Sqrt((fourth-variance*variance)/20000) {
		t.Fatalf("mean %g variance %g; want %g %g", sum/20000, estimated, mean, variance)
	}
}

func TestPoissonBinomialMomentsAndRepeatability(t *testing.T) {
	discreteMoments[float32](t)
	discreteMoments[float64](t)
}

func TestHypergeometricSupportMomentsAndRepeatability(t *testing.T) {
	for _, a := range [][3]uint64{{10, 3, 4}, {10, 7, 8}, {50, 25, 25}, {1000, 1, 999}, {100000, 400, 300}, {1000000, 500000, 10}, {1 << 31, 1 << 30, 1000}} {
		n, k, d := float64(a[0]), float64(a[1]), float64(a[2])
		mean := d * k / n
		variance := d * (k / n) * (1 - k/n) * (n - d) / (n - 1)
		factorial := 1.0
		f := [4]float64{}
		for j := range f {
			z := float64(j)
			factorial *= (d - z) * (k - z) / (n - z)
			f[j] = factorial
		}
		fourth := f[3] + 6*f[2] + 7*f[1] + f[0] - 4*mean*(f[2]+3*f[1]+f[0]) + 6*mean*mean*(f[1]+f[0]) - 3*math.Pow(mean, 4)
		first, second := &splitMix64{57}, &splitMix64{57}
		sum, squares := 0.0, 0.0
		lower := uint64(0)
		if a[1]+a[2] > a[0] {
			lower = a[1] + a[2] - a[0]
		}
		for range 20000 {
			x := must(Hypergeometric(a[0], a[1], a[2], first))
			if x < lower || x > min(a[1], a[2]) || x != must(Hypergeometric(a[0], a[1], a[2], second)) {
				t.Fatal(a, x)
			}
			sum += float64(x)
			squares += math.Pow(float64(x)-mean, 2)
		}
		checkDiscreteMoments(t, sum, squares, mean, variance, fourth)
	}
}

func multinomialProperties[T Float](t *testing.T) {
	first, second := &splitMix64{57}, &splitMix64{57}
	weights := []T{1, 0, 2, 3}
	sums := [4]uint64{}
	for range 20000 {
		out, repeated := make([]uint64, 4), make([]uint64, 4)
		if err := Multinomial(60, weights, out, first); err != nil {
			t.Fatal(err)
		}
		if err := Multinomial(60, weights, repeated, second); err != nil {
			t.Fatal(err)
		}
		if !slices.Equal(out, repeated) || out[0]+out[1]+out[2]+out[3] != 60 || out[1] != 0 {
			t.Fatal(out, repeated)
		}
		for i, x := range out {
			sums[i] += x
		}
	}
	for i, p := range []float64{1.0 / 6, 0, 2.0 / 6, 0.5} {
		if math.Abs(float64(sums[i])/20000-60*p) > 5*math.Sqrt(60*p*(1-p)/20000) {
			t.Fatal(sums)
		}
	}
	for i := range 3 {
		weights := make([]T, 3)
		weights[i] = 1
		out := make([]uint64, 3)
		if err := Multinomial(100, weights, out, alarmSource{}); err != nil || out[i] != 100 {
			t.Fatal(out, err)
		}
	}
}

func TestMultinomialProperties(t *testing.T) {
	multinomialProperties[float32](t)
	multinomialProperties[float64](t)
}
