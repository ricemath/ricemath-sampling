package sampling

import (
	"strings"
	"testing"
)

func floatList[T Float](s string) []T {
	return parseList(choose(s == "", "-", s), func(v string) T { return fromF64[T](number(v)) })
}

func replayGroup[T Float](t *testing.T, file string, rows int, calls map[string]func(string, string) (T, error)) {
	total := 0
	for name, call := range calls {
		report := runReplay(t.Errorf, file+choose(is32[T](), "_f32.tsv", ".tsv"), name, call, checkFloat[T])
		t.Logf("%s %s: %+v", file, name, report)
		require(t, report.Rows > 0 && report.ErrorRows > 0 && report.XRows > 0, report)
		total += report.Rows
	}
	require(t, total == rows, total)
}

func scalarReplay[T Float](draw func([]T, RandomSource) (T, error)) func(string, string) (T, error) {
	return func(v, a string) (T, error) {
		return sampleAt(v, func(r RandomSource) (T, error) { return draw(floatList[T](a), r) })
	}
}

func truncatedReplay[T Float](t *testing.T) {
	replayGroup(t, "../data/normal_truncated", 164, map[string]func(string, string) (T, error){
		"normal_truncated": scalarReplay(func(a []T, r RandomSource) (T, error) { return NormalTruncated(a[0], a[1], r) }),
		"normal_between":   scalarReplay(func(a []T, r RandomSource) (T, error) { return NormalBetween(a[0], a[1], a[2], a[3], r) }),
	})
}

func TestNormalTruncatedNormalBetweenReplay(t *testing.T) {
	truncatedReplay[float64](t)
	truncatedReplay[float32](t)
}

func matrixReplay[T Float](cholesky bool) func(string, string) (T, error) {
	return func(v, a string) (T, error) {
		r, _ := seeded(v)
		parts := strings.Split(a, ";")
		mean, lower := floatList[T](parts[0]), floatList[T](parts[1])
		n := len(mean)
		if cholesky {
			n = indexNumber(parts[0])
			mean = make([]T, n*n)
		}
		out := make([]T, len(mean)+choose(strings.HasPrefix(v, "badlower/") || strings.HasPrefix(v, "badout/"), 1, 0))
		var err error
		if cholesky {
			err = CholeskyLower(lower, n, out)
		} else {
			err = MultivariateNormal(mean, lower, out, r)
		}
		if err != nil {
			return 0, err
		}
		return out[indexNumber(strings.Split(v, "/j")[1])], nil
	}
}
