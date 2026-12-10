package sampling

import (
	"strings"
	"testing"
)

func gammaReplay[T Float](t *testing.T) {
	replayGroup(t, "values", 311, map[string]func(string, string) (T, error){
		"gamma":       scalarReplay(func(a []T, r RandomSource) (T, error) { return Gamma(a[0], a[1], r) }),
		"beta":        scalarReplay(func(a []T, r RandomSource) (T, error) { return Beta(a[0], a[1], r) }),
		"chi_squared": scalarReplay(func(a []T, r RandomSource) (T, error) { return ChiSquared(a[0], r) }),
		"student_t":   scalarReplay(func(a []T, r RandomSource) (T, error) { return StudentT(a[0], r) }),
	})
	replayGroup(t, "tests/data/dirichlet", choose(is32[T](), 134, 136), map[string]func(string, string) (T, error){
		"fisher_f": scalarReplay(func(a []T, r RandomSource) (T, error) { return FisherF(a[0], a[1], r) }),
		"dirichlet": func(v, a string) (T, error) {
			r, _ := seeded(v)
			alpha := floatList[T](a)
			out := make([]T, len(alpha))
			if err := Dirichlet(alpha, out, r); err != nil {
				return 0, err
			}
			return out[indexNumber(strings.Split(v, "/j")[1])], nil
		},
	})
}

func TestGammaBetaChiSquaredStudentTDirichletFisherFCholeskyLowerMultivariateNormalNormalBetweenReplay(t *testing.T) {
	truncatedReplay[float64](t)
	truncatedReplay[float32](t)
	matricesReplay[float64](t)
	matricesReplay[float32](t)
	gammaReplay[float64](t)
	gammaReplay[float32](t)
}
