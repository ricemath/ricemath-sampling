import com.ricemath.sampling.kotlin.RandomSource
import com.ricemath.sampling.kotlin.Sampling
import com.ricemath.sampling.kotlin.SamplingException

fun main() {
    // A small random source (SplitMix64). In real work, use a generator of good quality.
    var state = 42L
    val source = RandomSource {
        state += -0x61c8864680b583ebL
        var z = state
        z = (z xor (z ushr 30)) * -0x40a7b892e31b1a47L
        z = (z xor (z ushr 27)) * -0x6b2fb644ecceee15L
        z xor (z ushr 31)
    }

    println("normal: " + Sampling.normal(mean = 10.0, standardDeviation = 2.0, source = source))
    println("exponential: " + Sampling.exponential(rate = 0.5, source = source))
    val items = longArrayOf(0, 1, 2, 3, 4, 5)
    Sampling.shuffleU64(items, source)
    println("shuffled: " + items.contentToString())
    try {
        Sampling.exponential(rate = -1.0, source = source)
    } catch (e: SamplingException) {
        println("error: " + e.kind() + " in " + e.field() + ": " + e.reason())
    }
}
