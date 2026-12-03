"""Match the C example with a caller-owned SplitMix64 source and shared draw order."""

import sys

import ricemath_sampling as sampling


class SplitMix64:
    """Yield the same unsigned words as the C example source."""

    def __init__(self, seed: int) -> None:
        """Keep the caller's initial state."""
        self.state = seed

    def __iter__(self) -> "SplitMix64":
        """Return this word iterator."""
        return self

    def __next__(self) -> int:
        """Advance the state and return one unsigned word."""
        mask = (1 << 64) - 1
        self.state = (self.state + 0x9E3779B97F4A7C15) & mask
        word = self.state
        word = ((word ^ (word >> 30)) * 0xBF58476D1CE4E5B9) & mask
        word = ((word ^ (word >> 27)) * 0x94D049BB133111EB) & mask
        return word ^ (word >> 31)


def main() -> None:
    """Print samples, caller buffers and a native error in the C formats."""
    rng = SplitMix64(42)
    sys.stdout.write(f"uniform_open {sampling.uniform_open(1 << 63):.17g}\n")
    sys.stdout.write(f"standard_normal {sampling.standard_normal(rng):.17g}\n")
    sys.stdout.write(f"normal {sampling.normal(10.0, 2.0, rng):.17g}\n")
    sys.stdout.write(f"gamma {sampling.gamma(2.0, 1.0, rng):.17g}\n")
    threshold, alias, work = [0] * 4, [0] * 4, [0] * 4
    total = sampling.alias_build([1, 2, 3, 4], threshold, alias, work)
    sys.stdout.write(f"alias total {total}")
    for _ in range(5):
        sys.stdout.write(f" {sampling.alias_sample(threshold, alias, total, rng)}")
    sys.stdout.write("\n")
    chosen = [0] * 3
    sampling.choose_sorted(10, chosen, rng)
    sys.stdout.write("choose_sorted " + " ".join(str(value) for value in chosen) + "\n")
    strata = [0.0] * 4
    sampling.stratified_f32(strata, rng)
    sys.stdout.write("stratified_f32" + "".join(f" {value:.9g}" for value in strata) + "\n")
    try:
        sampling.pareto(0.002, 1.0, SplitMix64(13))
    except sampling.NoValueError as error:
        sys.stdout.write(
            f"pareto {error.status} {error.kind_name} {sampling.__version__} {error.reason}\n"
        )


if __name__ == "__main__":
    main()
