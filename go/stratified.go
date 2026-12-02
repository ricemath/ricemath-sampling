package sampling

// Stratified fills dimensionless strata with (i+U)/n, drawing one UniformOpen per index.
// InvalidInputError names out unless its length is in 1..2^32; checks precede draws.
func Stratified[T Float](out []T, rng RandomSource) error {
	n := len(out)
	if n == 0 || uint64(n) >= 1<<32 {
		return &InvalidInputError{Name: "out", Reason: "length must be in 1..2^32"}
	}
	for i := range out {
		out[i] = (T(uint32(i)) + UniformOpen[T](rng.NextU64())) / T(uint32(n))
	}
	return nil
}

func latinLengths(n, out, perm int) error {
	if n <= 0 || uint64(n) >= 1<<32 {
		return &InvalidInputError{Name: "n", Reason: "must be in 1..2^32"}
	}
	if out < n || out%n != 0 {
		return &InvalidInputError{Name: "out", Reason: "length must be at least n and a multiple of n"}
	}
	if perm != n {
		return &InvalidInputError{Name: "perm", Reason: "length must equal n"}
	}
	return nil
}

// LatinHypercube fills dimensionless point-major coordinates with (perm[i]+U)/n.
// Each coordinate resets and shuffles perm before drawing UniformOpen for each point.
// InvalidInputError names n, out or perm in order; NoConvergenceError from Shuffle propagates.
func LatinHypercube[T Float](n int, out []T, perm []uint32, rng RandomSource) error {
	if err := latinLengths(n, len(out), len(perm)); err != nil {
		return err
	}
	d := len(out) / n
	for j := range d {
		for i := range perm {
			perm[i] = uint32(i)
		}
		if err := Shuffle(perm, rng); err != nil {
			return err
		}
		for i, stratum := range perm {
			out[i*d+j] = (T(stratum) + UniformOpen[T](rng.NextU64())) / T(uint32(n))
		}
	}
	return nil
}

// LatinHypercubeCentred fills dimensionless point-major coordinates with (2*perm[i]+1)/(2*n).
// Each coordinate resets and shuffles perm, with no uniform offset draws.
// InvalidInputError names n, out or perm in order; NoConvergenceError from Shuffle propagates.
func LatinHypercubeCentred[T Float](n int, out []T, perm []uint32, rng RandomSource) error {
	if err := latinLengths(n, len(out), len(perm)); err != nil {
		return err
	}
	denominator := T(uint32(n)) * 2
	d := len(out) / n
	for j := range d {
		for i := range perm {
			perm[i] = uint32(i)
		}
		if err := Shuffle(perm, rng); err != nil {
			return err
		}
		for i, stratum := range perm {
			out[i*d+j] = (T(T(stratum)*2) + 1) / denominator
		}
	}
	return nil
}

// JitteredGrid fills dimensionless coordinates with (cell+U)/k in lexicographic cell order.
// The last coordinate changes fastest; each coordinate draws one UniformOpen.
// InvalidInputError names k, d or out in order for zero dimensions, k^d>=2^32 or wrong length.
func JitteredGrid[T Float](k uint32, d int, out []T, rng RandomSource) error {
	if k == 0 {
		return &InvalidInputError{Name: "k", Reason: "must be positive"}
	}
	if d <= 0 {
		return &InvalidInputError{Name: "d", Reason: "must be positive"}
	}
	cells := uint64(1)
	if k > 1 {
		for range d {
			cells *= uint64(k)
			if cells >= 1<<32 {
				return &InvalidInputError{Name: "d", Reason: "k^d must be below 2^32"}
			}
		}
	}
	if uint64(d) > uint64(^uint(0)>>1)/cells {
		return &InvalidInputError{Name: "out", Reason: "length overflow"}
	}
	if len(out) != int(cells)*d {
		return &InvalidInputError{Name: "out", Reason: "length must equal k^d * d"}
	}
	for p := uint64(0); p < cells; p++ {
		divisor := cells / uint64(k)
		for j := range d {
			digit := (p / divisor) % uint64(k)
			out[int(p)*d+j] = (T(uint32(digit)) + UniformOpen[T](rng.NextU64())) / T(k)
			divisor /= uint64(k)
		}
	}
	return nil
}
