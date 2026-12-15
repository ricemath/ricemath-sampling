package main

import (
	"errors"
	"fmt"

	sampling "ricemath.com/sampling"
)

func main() {
	// A rate of 0 is not allowed. The call checks the input before it draws, so no source is needed.
	_, err := sampling.Exponential[float64](0, nil)
	fmt.Printf("invalid input: %t\n", errors.Is(err, sampling.ErrInvalidInput))
	var detail *sampling.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument %s: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("%v\n", err)
}
