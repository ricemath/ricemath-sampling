// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run python3 -I tools/gen_kotlin.py to write it again.

package com.ricemath.sampling.kotlin

/** A source of 64 random bits. Write one as `RandomSource { ... }`. */
typealias RandomSource = com.ricemath.sampling.RandomSource

/** The error that a function throws when the library rejects the input. */
typealias SamplingException = com.ricemath.sampling.SamplingException

/** The kind of an error: `INVALID_INPUT`, `NO_VALUE` and others. */
typealias ErrorKind = com.ricemath.sampling.ErrorKind

/**
 * The result of `Sampling.reservoirSkipNext`.
 *
 * @property out the number of items to skip
 * @property slot the slot that the next kept item replaces
 */
data class ReservoirSkip(val out: Long, val slot: Long)
