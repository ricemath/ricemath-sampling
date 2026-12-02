package sampling

import "math/bits"

// RandomSource supplies dimensionless independent uniform words; no errors or quality checks.
type RandomSource interface {
	// NextU64 returns the next independent uniform 64 bits.
	NextU64() uint64
}

// BelowRoundLimit is the maximum number of words drawn by UniformBelow.
const BelowRoundLimit = 64

func exactFromU64[T Float](v uint64) T {
	return scalePow2(T(uint32(v>>32)), 32) + T(uint32(v&0xffffffff))
}

// UniformOpen returns the dimensionless (2*j+1)*2^-M, j=bits>>(65-M),
// M=53 or 24. It uses no source, never returns 0 or 1, and has no errors.
func UniformOpen[T Float](bits uint64) T {
	m := digits[T]()
	j := bits >> (65 - m)
	return scalePow2(exactFromU64[T](2*j+1), -m)
}

// UniformFine returns dimensionless (2^(M-1)+t)*2^(-M-z) in (0,1), without errors.
// Leading zeros z (capped at 1021 or 125) precede a word supplying t.
// An all-zero source terminates at the smallest positive normal value.
func UniformFine[T Float](rng RandomSource) T {
	m, limit := digits[T](), choose(is32[T](), 125, 1021)
	zeros, w := 0, rng.NextU64()
	for w == 0 && zeros+64 < limit {
		zeros += 64
		w = rng.NextU64()
	}
	zeros = min(zeros+bits.LeadingZeros64(w), limit)
	t := rng.NextU64() >> (65 - m)
	return scalePow2(exactFromU64[T]((uint64(1)<<(m-1))|t), -m-zeros)
}

// UniformBelow returns dimensionless high64(word*n), rejecting low64 < 2^64 mod n.
// InvalidInputError names zero n before draws; NoConvergenceError follows 64
// rejections. The result is unbiased in [0,n); even n=1 draws one word.
func UniformBelow(n uint64, rng RandomSource) (uint64, error) {
	if n == 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be at least 1"}
	}
	for range BelowRoundLimit {
		hi, lo := bits.Mul64(rng.NextU64(), n)
		if lo >= n || lo >= (-n)%n {
			return hi, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "uniform_below: every word was rejected"}
}

// Shuffle swaps i with UniformBelow(i+1), i=len-1 down to 1, preserving units.
// Each permutation has probability 1/len!; lengths below 2 draw nothing.
// NoConvergenceError propagates, possibly after swaps. Slice lengths fit uint64.
func Shuffle[V any](items []V, rng RandomSource) error {
	for i := len(items) - 1; i > 0; i-- {
		j, err := UniformBelow(uint64(i)+1, rng)
		if err != nil {
			return err
		}
		items[i], items[j] = items[j], items[i]
	}
	return nil
}
