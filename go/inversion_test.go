package sampling

import (
	"math"
	"slices"
	"testing"
)

func inversionCases[T Float]() []struct {
	name            string
	draw            func(T, T, RandomSource) (T, error)
	args            [2]T
	rows, errors, x int
} {
	return []struct {
		name            string
		draw            func(T, T, RandomSource) (T, error)
		args            [2]T
		rows, errors, x int
	}{
		{"exponential", func(a, _ T, r RandomSource) (T, error) { return Exponential(a, r) }, [2]T{1, 0}, 83, 3, 80},
		{"weibull", Weibull[T], [2]T{2, 3}, choose(is32[T](), 81, 82), 2, choose(is32[T](), 79, 80)},
		{"gumbel", Gumbel[T], [2]T{0, 1}, 62, 2, 60},
		{"logistic", Logistic[T], [2]T{0, 1}, 62, 2, 60},
		{"cauchy", Cauchy[T], [2]T{0, 1}, 61, 1, 60},
		{"pareto", Pareto[T], [2]T{2, 3}, choose(is32[T](), 76, 79), choose(is32[T](), 14, 9), choose(is32[T](), 62, 70)},
	}
}

func replayInversion[T Float](t *testing.T) {
	total := 0
	for _, tc := range inversionCases[T]() {
		t.Run(tc.name, func(t *testing.T) {
			report := replay(t.Errorf, tc.name, func(v string, a []T) (T, error) {
				second := T(0)
				if len(a) > 1 {
					second = a[1]
				}
				return sampleAt(v, func(r RandomSource) (T, error) { return tc.draw(a[0], second, r) })
			})
			t.Logf("replay: %+v", report)
			require(t, report.Rows == tc.rows && report.ErrorRows == tc.errors && report.XRows == tc.x, report)
			total += report.Rows
		})
	}
	require(t, total == choose(is32[T](), 425, 429), total)
}

func TestExponentialWeibullGumbelLogisticCauchyParetoReplay(t *testing.T) {
	t.Run("f64", replayInversion[float64])
	t.Run("f32", replayInversion[float32])
}

type inversionWords struct{ words []uint64 }

func (r *inversionWords) NextU64() uint64 {
	if len(r.words) == 0 {
		panic("unexpected draw")
	}
	w := r.words[0]
	r.words = r.words[1:]
	return w
}

type inversionNever struct{}

func (inversionNever) NextU64() uint64 { panic("invalid input drew a word") }

func inversionProperties[T Float](t *testing.T) {
	a, b := &splitMix64{123}, &splitMix64{123}
	for range 100 {
		for i, tc := range inversionCases[T]() {
			left := must(tc.draw(tc.args[0], tc.args[1], a))
			right := must(tc.draw(tc.args[0], tc.args[1], b))
			require(t, math.Float64bits(float64(left)) == math.Float64bits(float64(right)), tc.name)
			if i < 2 {
				require(t, left > 0, tc.name)
			}
			if i == 5 {
				require(t, left >= 3, tc.name)
			}
		}
	}
	for _, side := range []uint64{0, 1 << 63} {
		for _, words := range [][]uint64{{side, 1 << 5, 0}, {side, 0, 1 << 63, 0}} {
			value := must(Exponential(T(1), &inversionWords{words}))
			require(t, choose(side == 0, value > 0 && value < T(1e-17), value > T(41)), value)
		}
	}
	r := &splitMix64{42}
	e, l, c := make([]float64, 20001), make([]float64, 20001), make([]float64, 20001)
	for i := range e {
		e[i] = float64(must(Exponential(T(1), r)))
		l[i] = float64(must(Logistic(T(0), T(1), r)))
		c[i] = float64(must(Cauchy(T(0), T(1), r)))
	}
	for _, v := range [][]float64{e, l, c} {
		slices.Sort(v)
	}
	require(t, math.Abs(e[10000]-math.Ln2) < 0.03 && math.Abs(l[10000]) < 0.05 && math.Abs(c[10000]) < 0.05, "medians", e[10000], l[10000], c[10000])
	inversionInvalid[T](t)
}

func inversionInvalid[T Float](t *testing.T) {
	for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		_, err := Exponential(bad, inversionNever{})
		require(t, errorMatches("InvalidInput:rate", err), err)
		for _, tc := range inversionCases[T]()[1:] {
			_, err = tc.draw(tc.args[0], bad, inversionNever{})
			require(t, errorMatches("InvalidInput:scale", err), tc.name, err)
			if tc.name == "weibull" || tc.name == "pareto" {
				_, err = tc.draw(bad, 0, inversionNever{})
				require(t, errorMatches("InvalidInput:shape", err), err)
			} else if !isFinite(bad) {
				_, err = tc.draw(bad, 0, inversionNever{})
				require(t, errorMatches("InvalidInput:location", err), err)
			}
		}
	}
}
func TestInversionRoutePF64(t *testing.T) { inversionProperties[float64](t) }
func TestInversionRoutePF32(t *testing.T) { inversionProperties[float32](t) }
