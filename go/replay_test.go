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

func integer(s string) uint64 {
	v, err := strconv.ParseUint(s, 10, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func indexNumber(s string) int {
	v, err := strconv.Atoi(s)
	if err != nil {
		panic(err)
	}
	return v
}
func number(s string) float64 {
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		panic("bad fixture number: " + s)
	}
	return v
}

func fields(s string) []string {
	if s == "-" {
		return nil
	}
	return strings.Split(s, ",")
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
)

func errorMatches(want string, err error) bool {
	var invalid *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return (want == "NoValue" && errors.Is(err, ErrNoValue)) || (want == "NoConvergence" && errors.Is(err, ErrNoConvergence))
}

func readFixture(name string) *fixture.Table {
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		panic(err)
	}
	return table
}

func finishReplay(t replayLogger, report replayReport, failures []string) replayReport {
	if report.Rows == 0 {
		failures = append(failures, "no rows")
	}
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return report
}

// replay accepts every float argument shape as a variant and ordered, T-rounded
// slice, just as common::replay does. Route O: |y-o|<=k*eps*scale, or exact
// bits when bound<=0; route X: |y-x|<=bound+|x-o|. NaN never meets a bound.
func replay[T Float](t replayLogger, function string, f func(string, []T) (T, error)) replayReport {
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	table := readFixture(name)
	report := replayReport{}
	var failures []string
	for _, r := range table.Rows {
		if r[table.Col("function")] != function {
			continue
		}
		report.Rows++
		v, a := r[table.Col("variant")], r[table.Col("args")]
		raw := fields(a)
		args := make([]T, len(raw))
		for i, s := range raw {
			args[i] = fromF64[T](number(s))
		}
		y, err := f(v, args)
		at := fmt.Sprintf("%s %s variant=%s args=%s", name, function, v, a)
		failures = append(failures, checkFloat(r, table, at, y, err, &report)...)
	}
	return finishReplay(t, report, failures)
}

func checkFloat[T Float](r []string, table *fixture.Table, at string, value T, err error, report *replayReport) []string {
	want := r[table.Col("error")]
	if want != "-" {
		report.ErrorRows++
		if !errorMatches(want, err) {
			return []string{fmt.Sprintf("%s: expected %s, got %v", at, want, err)}
		}
		return nil
	}
	if err != nil {
		return []string{fmt.Sprintf("%s: unexpected error %v", at, err)}
	}
	y, o := float64(value), number(r[table.Col("o")])
	unit := float64(epsilon[T]()) * number(r[table.Col("scale")])
	bound := number(r[table.Col("k")]) * unit
	if unit > 0 {
		report.Worst = math.Max(report.Worst, math.Abs(y-o)/unit)
	}
	var failures []string
	exact := bound <= 0 && math.Float64bits(y) == math.Float64bits(o)
	if (bound <= 0 && !exact) || (!exact && !(math.Abs(y-o) <= bound)) {
		failures = append(failures, fmt.Sprintf("%s: route O got %g oracle %g bound %g", at, y, o, bound))
	}
	if s := r[table.Col("x")]; s != "-" {
		report.XRows++
		x := number(s)
		if !(math.Abs(y-x) <= bound+math.Abs(x-o)) {
			failures = append(failures, fmt.Sprintf("%s: route X got %g x %g", at, y, x))
		}
	}
	return failures
}

// replayInts accepts ordered text arguments so full-width integers stay exact.
// Successful lists must match exactly; errors must match kind and input name.
func replayInts(t replayLogger, function string, f func(string, []string) ([]uint64, error)) replayReport {
	table := readFixture("integers.tsv")
	report := replayReport{}
	var failures []string
	if !slices.Equal(table.Columns, []string{"function", "variant", "args", "error", "o"}) {
		panic("bad integer columns")
	}
	for _, r := range table.Rows {
		if r[0] != function {
			continue
		}
		report.Rows++
		got, err := f(r[1], fields(r[2]))
		ok := false
		if r[3] != "-" {
			report.ErrorRows++
			ok = errorMatches(r[3], err)
		} else {
			raw := fields(r[4])
			want := make([]uint64, len(raw))
			for i, s := range raw {
				want[i] = integer(s)
			}
			ok = err == nil && slices.Equal(got, want)
		}
		if !ok {
			failures = append(failures, fmt.Sprintf("integers.tsv %s variant=%s args=%s: got %v error %v, want %s error %s", function, r[1], r[2], got, err, r[4], r[3]))
		}
	}
	return finishReplay(t, report, failures)
}
