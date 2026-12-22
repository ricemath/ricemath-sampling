package com.ricemath.sampling;

/**
 * A source of random bits. The library has no generator of its own: you give it one.
 * The quality of the samples depends on the quality of this source.
 */
@FunctionalInterface
public interface RandomSource {
    /**
     * Returns 64 uniform random bits.
     *
     * @return the next 64 random bits
     */
    long nextU64();
}
