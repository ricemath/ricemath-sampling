package sampling

import (
	"testing"
)

func replayInversion[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name            string
		draw            func(T, T, RandomSource) (T, error)
		rows, errors, x int
	}{
		{"exponential", func(a, _ T, r RandomSource) (T, error) { return Exponential(a, r) }, 83, 3, 80},
		{"weibull", Weibull[T], choose(is32[T](), 81, 82), 2, choose(is32[T](), 79, 80)},
		{"gumbel", Gumbel[T], 62, 2, 60}, {"logistic", Logistic[T], 62, 2, 60},
		{"cauchy", Cauchy[T], 61, 1, 60},
		{"pareto", Pareto[T], choose(is32[T](), 76, 79), choose(is32[T](), 14, 9), choose(is32[T](), 62, 70)},
	} {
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
