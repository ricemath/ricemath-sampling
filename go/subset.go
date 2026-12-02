package sampling

import "slices"

// ChooseSorted returns a dimensionless uniform k-subset of [0,n), k=len(out), in increasing order.
// Floyd insertion draws UniformBelow(j+1) for j=n-k..n-1; empty output draws nothing.
// InvalidInputError names out if k>n; NoConvergenceError from UniformBelow propagates.
func ChooseSorted(n uint64, out []uint64, rng RandomSource) error {
	k := uint64(len(out))
	if k > n {
		return &InvalidInputError{Name: "out", Reason: "length must not exceed n"}
	}
	m := 0
	for j := n - k; j < n; j++ {
		v, err := UniformBelow(j+1, rng)
		if err != nil {
			return err
		}
		if _, found := slices.BinarySearch(out[:m], v); found {
			v = j
		}
		p, _ := slices.BinarySearch(out[:m], v)
		copy(out[p+1:m+1], out[p:m])
		out[p] = v
		m++
	}
	return nil
}

// ReservoirOffer applies Algorithm R: fill initial slots, then replace UniformBelow(seen+1) if below capacity.
// Items retain caller units; seen counts prior offers and increments only on success.
// InvalidInputError names items if empty, then seen if maximal; NoConvergenceError propagates.
func ReservoirOffer(items []uint64, seen *uint64, item uint64, rng RandomSource) error {
	if len(items) == 0 {
		return &InvalidInputError{Name: "items", Reason: "must not be empty"}
	}
	if *seen == ^uint64(0) {
		return &InvalidInputError{Name: "seen", Reason: "must be below u64::MAX"}
	}
	k := uint64(len(items))
	if *seen < k {
		items[*seen] = item
	} else {
		j, err := UniformBelow(*seen+1, rng)
		if err != nil {
			return err
		}
		if j < k {
			items[j] = item
		}
	}
	*seen++
	return nil
}

// ReservoirSkipStart returns dimensionless W=exp(ln(UniformFine)/k) for Algorithm L.
// InvalidInputError names k when zero, before any draw. Retain W between offers.
func ReservoirSkipStart[T Float](k uint64, rng RandomSource) (T, error) {
	if k == 0 {
		return 0, &InvalidInputError{Name: "k", Reason: "must be positive"}
	}
	return exp(ln(UniformFine[T](rng)) / T(exactFromU64[float64](k))), nil
}

// ReservoirSkipNext draws a geometric skip, a slot below k, then W*=exp(ln(UniformFine)/k).
// Counts, slots and W are dimensionless. InvalidInputError names k then w unless W is finite in (0,1).
// NoValueError from Geometric and NoConvergenceError from UniformBelow propagate without changing W.
func ReservoirSkipNext[T Float](k uint64, w *T, rng RandomSource) (uint64, uint64, error) {
	if k == 0 {
		return 0, 0, &InvalidInputError{Name: "k", Reason: "must be positive"}
	}
	if !isFinite(*w) || *w <= 0 || *w >= 1 {
		return 0, 0, &InvalidInputError{Name: "w", Reason: "must be finite and in (0, 1)"}
	}
	skip, err := Geometric(*w, rng)
	if err != nil {
		return 0, 0, err
	}
	slot, err := UniformBelow(k, rng)
	if err != nil {
		return 0, 0, err
	}
	*w *= exp(ln(UniformFine[T](rng)) / T(exactFromU64[float64](k)))
	return skip, slot, nil
}
