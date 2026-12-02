package sampling

import (
	"errors"
	"math"
	"testing"
)

// Given both precisions, sphere/ball draws retain their support and reproducibility.
func sphereProperties[T Float](t *testing.T) {
	for _, ball := range []bool{false, true} {
		a, b := &splitMix64{7}, &splitMix64{7}
		for range 1000 {
			x, y := make([]T, 3), make([]T, 3)
			draw := UnitSphere[T]
			if ball {
				draw = UnitBall[T]
			}
			require(t, draw(x, a) == nil && draw(y, b) == nil, x, y)
			sum := 0.0
			for i, v := range x {
				require(t, math.Float64bits(float64(v)) == math.Float64bits(float64(y[i])), x, y)
				sum += float64(v) * float64(v)
			}
			require(t, sum <= 1+8*float64(epsilon[T]()) && (ball || math.Abs(sum-1) <= 8*float64(epsilon[T]())), sum)
		}
	}
	for _, draw := range []func([]T, RandomSource) error{UnitSphere[T], UnitBall[T]} {
		r := &constantSource{}
		require(t, errorMatches("InvalidInput:out", draw(nil, r)) && r.calls == 0, r)
		require(t, errors.Is(draw(make([]T, 2), r), ErrNoConvergence), r)
	}
}

func TestUnitSphereUnitBallProperties(t *testing.T) {
	sphereProperties[float64](t)
	sphereProperties[float32](t)
}

func normalVectorEdges[T Float](t *testing.T) {
	r := &constantSource{}
	nan := fromF64[T](math.NaN())
	out := []T{7, 8}
	for _, tc := range []struct {
		name string
		err  error
	}{
		{"n", CholeskyLower([]T{1}, -1, []T{0})},
		{"covariance", CholeskyLower([]T{1}, int(math.Sqrt(float64(^uint(0)>>1)))+1, []T{0})},
		{"n", CholeskyLower([]T{1}, int(^uint(0)>>1), []T{0})},
		{"mean", MultivariateNormal([]T{nan}, []T{1}, out, r)},
		{"lower", MultivariateNormal([]T{1}, []T{nan}, out, r)},
		{"out", MultivariateNormal([]T{1}, []T{1}, out, r)},
	} {
		require(t, errorMatches("InvalidInput:"+tc.name, tc.err) && r.calls == 0, tc, r)
	}
	require(t, out[0] == 7 && out[1] == 8, out)
	_, err := NormalBetween(nan, T(0), T(0), T(1), r)
	require(t, errorMatches("InvalidInput:mean", err) && r.calls == 0, err, r)
	_, err = NormalBetween(T(0), T(0), T(0), T(1), r)
	require(t, errorMatches("InvalidInput:std_dev", err) && r.calls == 0, err, r)
	_, err = NormalTruncated(T(-1), T(1), &constantSource{word: ^uint64(0)})
	require(t, errors.Is(err, ErrNoConvergence), err)
	big := fromF64[T](choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	err = MultivariateNormal([]T{big}, []T{big}, make([]T, 1), &constantSource{word: (1 << 63) | 1})
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = Gamma(T(1), T(1), &constantSource{word: ^uint64(0)})
	require(t, errors.Is(err, ErrNoConvergence), err)
	_, err = Beta(fromF64[T](1e-20), fromF64[T](1e-20), &splitMix64{1})
	require(t, errors.Is(err, ErrNoValue), err)
}

func TestMultivariateNormalNormalBetweenEdges(t *testing.T) {
	normalVectorEdges[float64](t)
	normalVectorEdges[float32](t)
}
