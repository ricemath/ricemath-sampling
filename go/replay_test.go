package sampling

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/sampling/internal/fixture"
)

type splitMix64 struct{ state uint64 }

func (r *splitMix64) NextU64() uint64 {
	r.state += 0x9e3779b97f4a7c15
	z := r.state
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb
	return z ^ (z >> 31)
}

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
func integer(s string) uint64  { return must(strconv.ParseUint(s, 10, 64)) }
func indexNumber(s string) int { return must(strconv.Atoi(s)) }
func number(s string) float64  { return must(strconv.ParseFloat(s, 64)) }
func parseList[V any](s string, parse func(string) V) []V {
	if s == "-" {
		return nil
	}
	parts := strings.Split(s, ",")
	values := make([]V, len(parts))
	for i, p := range parts {
		values[i] = parse(p)
	}
	return values
}

func seeded(v string) (source *splitMix64, index int) {
	fields := map[byte]string{'i': "0"}
	for _, part := range strings.Split(v, "/") {
		if len(part) > 1 {
			if _, err := strconv.ParseUint(part[1:], 10, 64); err == nil {
				fields[part[0]] = part[1:]
			}
		}
	}
	return &splitMix64{integer(fields['s'])}, indexNumber(fields['i'])
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type replayLogger func(string, ...any)

func errorMatches(want string, err error) bool {
	var invalid *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return (want == "NoValue" && errors.Is(err, ErrNoValue)) || (want == "NoConvergence" && errors.Is(err, ErrNoConvergence))
}

func runReplay[V any](t replayLogger, name, function string, f func(string, string) (V, error), check func(V, []string, *replayReport) bool) replayReport {
	report := replayReport{}
	var failures []string
	path := name
	if !filepath.IsAbs(name) {
		path = "testdata/fixtures/" + name
	}
	for _, r := range must(fixture.Read(path)).Rows {
		if r[0] != function {
			continue
		}
		report.Rows++
		got, err := f(r[1], r[2])
		wantError := r[3] != "-"
		report.ErrorRows += choose(wantError, 1, 0)
		ok := (wantError && errorMatches(r[3], err)) || (!wantError && err == nil && check(got, r, &report))
		if !ok {
			failures = append(failures, fmt.Sprintf("%s %s variant=%s args=%s: got %v error %v; expected %s error %s", name, function, r[1], r[2], got, err, r[4], r[3]))
		}
	}
	if report.Rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) > 0 {
		t("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return report
}

// replay passes ordered T-rounded arguments. O: |y-o|<=k*eps*scale (exact bits
// if bound<=0). X: |y-x|<=bound+|x-o|. NaN fails; tolerances are unchanged.
func replay[T Float](t replayLogger, function string, f func(string, []T) (T, error)) replayReport {
	name := choose(is32[T](), "values_f32.tsv", "values.tsv")
	return runReplay(t, name, function, func(v, a string) (T, error) {
		return f(v, parseList(a, func(s string) T { return fromF64[T](number(s)) }))
	}, checkFloat[T])
}

func checkFloat[T Float](value T, r []string, state *replayReport) bool {
	y, o := float64(value), number(r[4])
	unit := float64(epsilon[T]()) * number(r[6])
	bound := number(r[7]) * unit
	if unit > 0 && !math.IsNaN(y-o) {
		state.Worst = math.Max(state.Worst, math.Abs(y-o)/unit)
	}
	exact := bound <= 0 && math.Float64bits(y) == math.Float64bits(o)
	ok := exact || (bound > 0 && math.Abs(y-o) <= bound)
	if r[8] != "-" {
		state.XRows++
		x := number(r[8])
		ok = math.Abs(y-x) <= bound+math.Abs(x-o) && ok
	}
	return ok
}

func replayInts(t replayLogger, function string, f func(string, []string) ([]uint64, error)) replayReport {
	return runReplay(t, "integers.tsv", function, func(v, a string) ([]uint64, error) { return f(v, parseList(a, func(s string) string { return s })) }, func(got []uint64, r []string, _ *replayReport) bool {
		return slices.Equal(got, parseList(r[4], integer))
	})
}

// edgeKinds is a copy of EDGE_KINDS of tests/sverif.rs (D5.15); that test proves Rust gives it.
var edgeKinds = []struct {
	function string
	want     [4]string
}{
	{"exponential", [4]string{"rate", "rate", "rate", "ok"}},
	{"geometric", [4]string{"p", "p", "p", "p"}},
	{"bernoulli", [4]string{"p", "ok", "p", "p"}},
	{"chi_squared", [4]string{"degrees_of_freedom", "degrees_of_freedom", "degrees_of_freedom", "ok"}},
	{"student_t", [4]string{"degrees_of_freedom", "degrees_of_freedom", "degrees_of_freedom", "ok"}},
}

func errorKind(err error) string {
	var invalid *InvalidInputError
	if err == nil {
		return "ok"
	}
	if errors.As(err, &invalid) {
		return invalid.Name
	}
	return err.Error()
}

func edgeKind[T Float](function string, x T) string {
	rng := &splitMix64{1}
	var err error
	switch function {
	case "exponential":
		_, err = Exponential(x, rng)
	case "geometric":
		_, err = Geometric(x, rng)
	case "bernoulli":
		_, err = Bernoulli(x, rng)
	case "chi_squared":
		_, err = ChiSquared(x, rng)
	case "student_t":
		_, err = StudentT(x, rng)
	default:
		return "no function " + function
	}
	return errorKind(err)
}

func TestD515EdgeInputsGiveTheRustErrorKind(t *testing.T) {
	for _, row := range edgeKinds {
		for k, x := range []float64{math.NaN(), 0, -1, math.MaxFloat64} {
			if got := edgeKind(row.function, x); got != row.want[k] {
				t.Errorf("%s f64 input %d: %s, want %s", row.function, k, got, row.want[k])
			}
			x32 := []float32{float32(math.NaN()), 0, -1, math.MaxFloat32}[k]
			if got := edgeKind(row.function, x32); got != row.want[k] {
				t.Errorf("%s f32 input %d: %s, want %s", row.function, k, got, row.want[k])
			}
		}
	}
}

func TestD516ShortBufferGivesAnErrorAndKeepsTheNextElement(t *testing.T) {
	threshold, alias, work := []uint64{7, 7, 7}, []uint32{7, 7, 7}, []uint32{7, 7, 7}
	_, err := AliasBuild([]uint64{3, 0, 1}, threshold[:2], alias, work)
	if errorKind(err) != "threshold" || threshold[2] != 7 {
		t.Errorf("alias_build short threshold: %v, next element %d", err, threshold[2])
	}
	out, perm := []float64{7, 7, 7, 7}, []uint32{7, 7}
	err = LatinHypercube(2, out[:3], perm, &splitMix64{1})
	if errorKind(err) != "out" || math.Float64bits(out[3]) != math.Float64bits(7) {
		t.Errorf("latin_hypercube short out: %v, next element %v", err, out[3])
	}
}

// TestD510FreshWordsEqualRust runs the fresh uniform_below points of
// tests/sverif/generated/fresh_points.tsv (seeds outside the fixtures); the Rust test
// fresh_exact_points checks Rust against the same rows, so equal values mean equal bits.
func TestD510FreshWordsEqualRust(t *testing.T) {
	text := repoFile(t, "tests/sverif/generated/fresh_points.tsv")
	count := 0
	for _, line := range strings.Split(string(text), "\n") {
		f := strings.Split(line, "\t")
		if len(f) < 6 || f[0] != "uniform_below" {
			continue
		}
		got := must(UniformBelow(integer(f[3]), &splitMix64{integer(f[2])}))
		if got != integer(f[5]) {
			t.Errorf("uniform_below seed %s n %s: %d, want %s", f[2], f[3], got, f[5])
		}
		count++
	}
	if count == 0 {
		t.Error("no fresh uniform_below rows")
	}
}

func sampleAt[V any](v string, draw func(RandomSource) (V, error)) (last V, err error) {
	r, index := seeded(v)
	for range index + 1 {
		if last, err = draw(r); err != nil {
			return last, err
		}
	}
	return last, err
}
