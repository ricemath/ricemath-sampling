package sampling

// WeightedReservoirOffer retains the largest keys ln(UniformFine)/weight, replacing the first minimum.
// Items retain caller units; weights share a relative scale, and keys have inverse-weight units.
// Zero weight draws nothing. InvalidInputError names items, keys, len then weight, before draws or writes.
// Positive tiny weights can yield negative-infinite keys. Length increases only while filling capacity.
func WeightedReservoirOffer[T Float](items []uint64, keys []T, length *int, item uint64, weight T, rng RandomSource) error {
	k := len(items)
	if k == 0 {
		return &InvalidInputError{Name: "items", Reason: "must not be empty"}
	}
	if len(keys) != k {
		return &InvalidInputError{Name: "keys", Reason: "length must equal items"}
	}
	if *length < 0 || *length > k {
		return &InvalidInputError{Name: "len", Reason: "must not exceed reservoir capacity"}
	}
	if !isFinite(weight) || weight < 0 {
		return &InvalidInputError{Name: "weight", Reason: "must be finite and nonnegative"}
	}
	if weight <= 0 {
		return nil
	}
	key := ln(UniformFine[T](rng)) / weight
	if *length < k {
		items[*length], keys[*length] = item, key
		*length++
		return nil
	}
	smallest := 0
	for j := 1; j < k; j++ {
		if keys[j] < keys[smallest] {
			smallest = j
		}
	}
	if keys[smallest] < key {
		items[smallest], keys[smallest] = item, key
	}
	return nil
}
