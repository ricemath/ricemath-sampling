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

func seeded(variant string) (*splitMix64, int) {
	var seed uint64
	index := 0
	found := false
	for _, p := range strings.Split(variant, "/") {
		if len(p) < 2 {
			continue
		}
		v, err := strconv.ParseUint(p[1:], 10, 64)
		if err != nil {
			continue
		}
		switch p[0] {
		case 's':
			seed, found = v, true
		case 'i':
			index = indexNumber(p[1:])
		}
	}
	if !found {
		panic("variant has no s<seed>")
	}
	return &splitMix64{seed}, index
}

type (
	replayReport struct {
		Rows, ErrorRows, XRows int
		Worst                  float64
	}
	replayLogger interface{ Errorf(string, ...any) }
	replayState  struct {
		replayReport
		failures []string
		at       string
	}
)

func (s *replayState) check(ok bool, format string, args ...any) {
	if !ok {
		s.failures = append(s.failures, s.at+": "+fmt.Sprintf(format, args...))
	}
}

func errorMatches(want string, err error) bool {
	var invalid *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return (want == "NoValue" && errors.Is(err, ErrNoValue)) || (want == "NoConvergence" && errors.Is(err, ErrNoConvergence))
}

// runReplay collects every failure into one Errorf, including missing rows.
// Argument strings preserve full-width integers; errors match kind and input name.
func runReplay[V any](t replayLogger, name, function string, f func(string, []string) (V, error), check func(V, []string, *replayState)) replayReport {
	table := must(fixture.Read("../tests/fixtures/" + name))
	state := &replayState{}
	for _, r := range table.Rows {
		if r[0] != function {
			continue
		}
		state.Rows++
		state.at = fmt.Sprintf("%s %s variant=%s args=%s", name, function, r[1], r[2])
		got, err := f(r[1], parseList(r[2], func(s string) string { return s }))
		want := r[3]
		switch {
		case want != "-":
			state.ErrorRows++
			state.check(errorMatches(want, err), "expected %s, got %v", want, err)
		case err != nil:
			state.check(false, "unexpected error %v", err)
		default:
			check(got, r, state)
		}
	}
	state.check(state.Rows > 0, "no rows of %s", function)
	if len(state.failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(state.failures), strings.Join(state.failures, "\n"))
	}
	return state.replayReport
}

// replay accepts every float argument shape as a variant and ordered, T-rounded
// slice. Route O: |y-o|<=k*eps*scale, exact bits when bound<=0. Route X:
// |y-x|<=bound+|x-o|. NaN never meets a bound. No tolerance is widened.
func replay[T Float](t replayLogger, function string, f func(string, []T) (T, error)) replayReport {
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	return runReplay(t, name, function, func(v string, raw []string) (T, error) {
		args := make([]T, len(raw))
		for i, s := range raw {
			args[i] = fromF64[T](number(s))
		}
		return f(v, args)
	}, checkFloat[T])
}

func checkFloat[T Float](value T, r []string, state *replayState) {
	y, o := float64(value), number(r[4])
	unit := float64(epsilon[T]()) * number(r[6])
	bound := number(r[7]) * unit
	if unit > 0 {
		state.Worst = math.Max(state.Worst, math.Abs(y-o)/unit)
	}
	exact := bound <= 0 && math.Float64bits(y) == math.Float64bits(o)
	state.check(exact || (bound > 0 && math.Abs(y-o) <= bound), "route O got %g oracle %g bound %g", y, o, bound)
	if r[8] != "-" {
		state.XRows++
		x := number(r[8])
		state.check(math.Abs(y-x) <= bound+math.Abs(x-o), "route X got %g x %g", y, x)
	}
}

// replayInts compares successful lists exactly, as tests/common/ints.rs does.
func replayInts(t replayLogger, function string, f func(string, []string) ([]uint64, error)) replayReport {
	return runReplay(t, "integers.tsv", function, f, func(got []uint64, r []string, s *replayState) {
		want := parseList(r[4], integer)
		s.check(slices.Equal(got, want), "expected %v, got %v", want, got)
	})
}
