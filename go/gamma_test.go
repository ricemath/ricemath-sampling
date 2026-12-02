package sampling

import (
	"math"
	"strings"
	"testing"
)

func gammaDraws[T Float]() []func(RandomSource) (T, error) {
	return []func(RandomSource) (T, error){
		func(r RandomSource) (T, error) { return Gamma(T(5), T(1), r) },
		func(r RandomSource) (T, error) { return Beta(T(2), T(5), r) },
		func(r RandomSource) (T, error) { return ChiSquared(T(3), r) },
		func(r RandomSource) (T, error) { return StudentT(T(5), r) },
	}
}

func replayGamma[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name            string
		rows, errors, x int
		draw            func([]T, RandomSource) (T, error)
	}{
		{"gamma", 99, 3, 96, func(a []T, r RandomSource) (T, error) { return Gamma(a[0], a[1], r) }},
		{"beta", 66, 2, 64, func(a []T, r RandomSource) (T, error) { return Beta(a[0], a[1], r) }},
		{"chi_squared", 65, 1, 64, func(a []T, r RandomSource) (T, error) { return ChiSquared(a[0], r) }},
		{"student_t", 81, 1, 80, func(a []T, r RandomSource) (T, error) { return StudentT(a[0], r) }},
	} {
		report := replay(t.Errorf, tc.name, func(v string, a []T) (T, error) {
			return sampleAt(v, func(r RandomSource) (T, error) { return tc.draw(a, r) })
		})
		t.Logf("%s: %+v", tc.name, report)
		require(t, report.Rows == tc.rows && report.ErrorRows == tc.errors && report.XRows == tc.x, report)
		total += report.Rows
	}
	require(t, total == 311, total)
	total = 0
	for _, name := range []string{"dirichlet", "fisher_f"} {
		total += replayData(t, "dirichlet", name, func(v, a string) (T, error) {
			args := floatList[T](a)
			if name == "fisher_f" {
				return sampleAt(v, func(r RandomSource) (T, error) { return FisherF(args[0], args[1], r) })
			}
			r, _ := seeded(v)
			out := make([]T, len(args))
			if err := Dirichlet(args, out, r); err != nil {
				return 0, err
			}
			return out[indexNumber(strings.Split(v, "/j")[1])], nil
		})
	}
	require(t, total == choose(is32[T](), 134, 136), total)
}

func TestGammaBetaChiSquaredStudentTDirichletFisherFReplay(t *testing.T) {
	replayGamma[float64](t)
	replayGamma[float32](t)
}
