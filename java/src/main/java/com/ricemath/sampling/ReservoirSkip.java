package com.ricemath.sampling;

/**
 * The result of {@link Sampling#reservoirSkipNext(long, double[], RandomSource)}.
 *
 * @param out the number of items to skip
 * @param slot the slot of the reservoir that the next kept item replaces
 */
public record ReservoirSkip(long out, long slot) {
}
