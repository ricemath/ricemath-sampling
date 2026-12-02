package sampling

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Given the generated data, when replayed, then routes O/X and named errors agree.
func replayData[T Float](t *testing.T, file, name string, call func(string, string) (T, error)) int {
	report := runReplay(t.Errorf, "../data/"+file+choose(is32[T](), "_f32.tsv", ".tsv"), name, call, checkFloat[T])
	t.Logf("%s %s: %+v", file, name, report)
	require(t, report.Rows > 0 && report.ErrorRows > 0 && report.XRows > 0, report)
	return report.Rows
}

func floatList[T Float](s string) []T {
	if s == "" {
		return nil
	}
	return parseList(s, func(v string) T { return fromF64[T](number(v)) })
}

func replayTruncated[T Float](t *testing.T) {
	total := 0
	for _, name := range []string{"normal_truncated", "normal_between"} {
		total += replayData(t, "normal_truncated", name, func(v, a string) (T, error) {
			args := floatList[T](a)
			return sampleAt(v, func(r RandomSource) (T, error) {
				if name == "normal_truncated" {
					return NormalTruncated(args[0], args[1], r)
				}
				return NormalBetween(args[0], args[1], args[2], args[3], r)
			})
		})
	}
	require(t, total == 164, total)
}

func matrixSample[T Float](name, v, a string) (T, error) {
	r, _ := seeded(v)
	parts := strings.Split(a, ";")
	j := indexNumber(strings.Split(v, "/j")[1])
	if name == "cholesky_lower" {
		n := indexNumber(parts[0])
		out := make([]T, n*n+choose(strings.HasPrefix(v, "badlower/"), 1, 0))
		if err := CholeskyLower(floatList[T](parts[1]), n, out); err != nil {
			return 0, err
		}
		return out[j], nil
	}
	mean := floatList[T](parts[0])
	out := make([]T, len(mean)+choose(strings.HasPrefix(v, "badout/"), 1, 0))
	if err := MultivariateNormal(mean, floatList[T](parts[1]), out, r); err != nil {
		return 0, err
	}
	return out[j], nil
}

func replayMatrices[T Float](t *testing.T) {
	total := 0
	for _, name := range []string{"cholesky_lower", "multivariate_normal"} {
		total += replayData(t, "multivariate_normal", name, func(v, a string) (T, error) { return matrixSample[T](name, v, a) })
	}
	require(t, total == 131, total)
}

func TestNormalTruncatedCholeskyLowerReplay(t *testing.T) {
	replayTruncated[float64](t)
	replayTruncated[float32](t)
	replayMatrices[float64](t)
	replayMatrices[float32](t)
}

func truncatedErrors[T Float](t *testing.T) {
	nan, inf := fromF64[T](math.NaN()), fromF64[T](math.Inf(1))
	r := &constantSource{}
	for _, tc := range []struct {
		lo, hi T
		name   string
	}{{nan, nan, "lower"}, {0, nan, "upper"}, {1, 1, "upper"}, {inf, 0, "upper"}, {-inf, -inf, "upper"}, {0x1p33, inf, "a"}} {
		_, err := NormalTruncated(tc.lo, tc.hi, r)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == tc.name && r.calls == 0, tc, err, r)
	}
}

func TestNormalTruncatedInputErrors(t *testing.T) {
	truncatedErrors[float64](t)
	truncatedErrors[float32](t)
}
