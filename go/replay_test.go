package sampling

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strconv"
	"strings"

	"github.com/ricemath/ricemath-sampling-rust/go/internal/fixture"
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

func seeded(v string) (*splitMix64, int) {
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

// runReplay collects all failed rows into one Errorf, including missing rows.
// Arguments preserve full-width integers; errors match kind and input name.
func runReplay[V any](t replayLogger, name, function string, f func(string, string) (V, error), check func(V, []string, *replayReport) bool) replayReport {
	report := replayReport{}
	var failures []string
	for _, r := range must(fixture.Read("../tests/fixtures/" + name)).Rows {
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

// replay accepts every float argument shape as a variant and ordered, T-rounded
// slice. Route O: |y-o|<=k*eps*scale, exact bits when bound<=0. Route X:
// |y-x|<=bound+|x-o|. NaN never meets a bound. No tolerance is widened.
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

// replayInts compares successful lists exactly, as tests/common/ints.rs does.
func replayInts(t replayLogger, function string, f func(string, []string) ([]uint64, error)) replayReport {
	return runReplay(t, "integers.tsv", function, func(v, a string) ([]uint64, error) { return f(v, parseList(a, func(s string) string { return s })) }, func(got []uint64, r []string, _ *replayReport) bool {
		return slices.Equal(got, parseList(r[4], integer))
	})
}

// sampleAt preserves the fixture's inclusive sample index and stops on error.
func sampleAt[V any](v string, draw func(RandomSource) (V, error)) (V, error) {
	r, index := seeded(v)
	for range index {
		if _, err := draw(r); err != nil {
			var zero V
			return zero, err
		}
	}
	return draw(r)
}
