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
