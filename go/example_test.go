package sampling_test

import (
	"errors"
	"fmt"
	"math"

	"github.com/ricemath/ricemath-sampling-rust/go"
)

// exampleSource repeats the fixture source in replay_test.go, starting at seed 1.
// Applications supply their own source of independent uniform 64-bit words.
type exampleSource struct{ state uint64 }

func (r *exampleSource) NextU64() uint64 {
	r.state += 0x9e3779b97f4a7c15
	z := r.state
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb
	return z ^ (z >> 31)
}

func ExampleUniformOpen() {
	// docs:start
	value := sampling.UniformOpen[float64](0)
	fmt.Printf("uniform_open %.10g\n", value)
	// docs:end
	// Output:
	// pending
}

func ExampleAliasBuild() {
	weights := []uint64{7}
	threshold := make([]uint64, len(weights))
	alias := make([]uint32, len(weights))
	work := make([]uint32, len(weights))
	total, err := sampling.AliasBuild(weights, threshold, alias, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("alias total %d threshold %v alias %v\n", total, threshold, alias)
	// Output:
	// pending
}

func ExampleStandardNormal() {
	rng := &exampleSource{state: 1}
	value, err := sampling.StandardNormal[float64](rng)
	if err != nil {
		panic(err)
	}
	fmt.Printf("standard_normal %.10g\n", value)
	// Output:
	// pending
}

func ExampleNormalTruncated() {
	rng := &exampleSource{state: 1}
	value, err := sampling.NormalTruncated(0, math.Inf(1), rng)
	if err != nil {
		panic(err)
	}
	fmt.Printf("normal_truncated %.10g\n", value)
	// Output:
	// pending
}

func Example_errors() {
	// docs:start
	// Invalid input is rejected before drawing, so no source is needed here.
	_, err := sampling.Exponential[float64](0, nil)
	fmt.Printf("invalid input: %t\n", errors.Is(err, sampling.ErrInvalidInput))
	var detail *sampling.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument %s: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("%v\n", err)
	// docs:end
	// Output:
	// pending
}
