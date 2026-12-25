package main

import (
	"fmt"

	sampling "ricemath.com/sampling"
)

func main() {
	value := sampling.UniformOpen[float64](0)
	fmt.Printf("uniform_open %.10g\n", value)
}
