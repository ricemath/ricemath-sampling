package sampling

import "testing"

func matricesReplay[T Float](t *testing.T) {
	replayGroup(t, "tests/data/multivariate_normal", 131, map[string]func(string, string) (T, error){"cholesky_lower": matrixReplay[T](true), "multivariate_normal": matrixReplay[T](false)})
}
