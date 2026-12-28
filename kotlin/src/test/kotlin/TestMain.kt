import com.ricemath.sampling.kotlin.ErrorKind
import com.ricemath.sampling.kotlin.RandomSource
import com.ricemath.sampling.kotlin.Sampling
import com.ricemath.sampling.kotlin.SamplingException
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.sqrt
import kotlin.system.exitProcess

/** The SplitMix64 generator that the replay data of this repository use. */
class SplitMix64(private var state: Long) : RandomSource {
    override fun nextU64(): Long {
        state += -0x61c8864680b583ebL
        var z = state
        z = (z xor (z ushr 30)) * -0x40a7b892e31b1a47L
        z = (z xor (z ushr 27)) * -0x6b2fb644ecceee15L
        return z xor (z ushr 31)
    }
}

private val failures = ArrayList<String>()

private fun check(condition: Boolean, message: String) {
    if (!condition) failures.add(message)
}

private fun repoFile(relative: String): Path {
    var dir: Path? = Path.of("").toAbsolutePath()
    while (dir != null && !Files.exists(dir.resolve("capi/include/ricemath_sampling.h"))) dir = dir.parent
    checkNotNull(dir) { "run the tests inside the repository" }
    return dir.resolve(relative)
}

private fun rows(relative: String): List<List<String>> =
    Files.readAllLines(repoFile(relative))
        .filter { it.isNotEmpty() && !it.startsWith("#") && !it.startsWith("function\t") }
        .map { it.split("\t") }

private fun part(variant: String, letter: Char, fallback: Long): Long {
    for (p in variant.split("/")) {
        if (p.length > 1 && p[0] == letter && p.substring(1).all { it.isDigit() }) {
            return p.substring(1).toULong().toLong()
        }
    }
    return fallback
}

private fun number(s: String): Double = when (s) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

private fun doubles(list: String): DoubleArray =
    if (list == "-" || list.isEmpty()) DoubleArray(0) else list.split(",").map { number(it) }.toDoubleArray()

private fun longs(list: String): LongArray =
    if (list == "-" || list.isEmpty()) LongArray(0) else list.split(",").map { it.toULong().toLong() }.toLongArray()

private fun finish(name: String) {
    if (failures.isEmpty()) {
        println("$name: ok")
        return
    }
    println("$name: ${failures.size} failures")
    failures.take(20).forEach { println(it) }
    exitProcess(1)
}

private fun <T> lastOf(variant: String, r: RandomSource, draw: (RandomSource) -> T): T {
    val n = part(variant, 'i', 0) + 1
    var last: T? = null
    for (i in 0 until n) last = draw(r)
    @Suppress("UNCHECKED_CAST")
    return last as T
}

private fun draw64(fn: String, a: DoubleArray, r: RandomSource): Double = when (fn) {
    "standard_normal" -> Sampling.standardNormal(r)
    "normal" -> Sampling.normal(mean = a[0], standardDeviation = a[1], source = r)
    "normal_tail" -> Sampling.normalTail(a[0], r)
    "exponential" -> Sampling.exponential(rate = a[0], source = r)
    "weibull" -> Sampling.weibull(shape = a[0], scale = a[1], source = r)
    "gumbel" -> Sampling.gumbel(location = a[0], scale = a[1], source = r)
    "logistic" -> Sampling.logistic(location = a[0], scale = a[1], source = r)
    "cauchy" -> Sampling.cauchy(location = a[0], scale = a[1], source = r)
    "pareto" -> Sampling.pareto(shape = a[0], scale = a[1], source = r)
    "gamma" -> Sampling.gamma(shape = a[0], scale = a[1], source = r)
    "beta" -> Sampling.beta(a[0], a[1], r)
    "chi_squared" -> Sampling.chiSquared(a[0], r)
    "student_t" -> Sampling.studentT(a[0], r)
    "uniform_fine" -> Sampling.uniformFine(r)
    else -> throw IllegalArgumentException(fn)
}

private fun draw32(fn: String, d: DoubleArray, r: RandomSource): Float {
    val a = FloatArray(d.size) { d[it].toFloat() }
    return when (fn) {
        "standard_normal" -> Sampling.standardNormalF32(r)
        "normal" -> Sampling.normal(a[0], a[1], r)
        "normal_tail" -> Sampling.normalTail(a[0], r)
        "exponential" -> Sampling.exponential(a[0], r)
        "weibull" -> Sampling.weibull(a[0], a[1], r)
        "gumbel" -> Sampling.gumbel(a[0], a[1], r)
        "logistic" -> Sampling.logistic(a[0], a[1], r)
        "cauchy" -> Sampling.cauchy(a[0], a[1], r)
        "pareto" -> Sampling.pareto(a[0], a[1], r)
        "gamma" -> Sampling.gamma(a[0], a[1], r)
        "beta" -> Sampling.beta(a[0], a[1], r)
        "chi_squared" -> Sampling.chiSquared(a[0], r)
        "student_t" -> Sampling.studentT(a[0], r)
        "uniform_fine" -> Sampling.uniformFineF32(r)
        else -> throw IllegalArgumentException(fn)
    }
}

private fun errorMatches(want: String, e: SamplingException): Boolean {
    if (want.startsWith("InvalidInput:")) {
        return e.kind() == ErrorKind.INVALID_INPUT && e.field() == want.substring(13)
    }
    return (want == "NoValue" && e.kind() == ErrorKind.NO_VALUE) ||
        (want == "NoConvergence" && e.kind() == ErrorKind.NO_CONVERGENCE)
}

private fun gridValue(fn: String, a: DoubleArray, row: List<String>, f32: Boolean): Double {
    val n = a[0].toInt()
    val d = if (a.size > 1) a[1].toInt() else 1
    val idx = part(row[1], 'i', 0).toInt()
    val g = SplitMix64(part(row[1], 's', 0))
    if (f32) {
        val out = FloatArray(n * d)
        if (fn == "stratified") Sampling.stratified(out, g) else Sampling.latinHypercube(n.toLong(), out, IntArray(n), g)
        return out[idx].toDouble()
    }
    val out = DoubleArray(n * d)
    if (fn == "stratified") Sampling.stratified(out, g) else Sampling.latinHypercube(n.toLong(), out, IntArray(n), g)
    return out[idx]
}

private fun floatValue(row: List<String>, a: DoubleArray, f32: Boolean): Double {
    val fn = row[0]
    if (fn == "uniform_open") {
        val bits = row[1].substring(1).toULong().toLong()
        return if (f32) Sampling.uniformOpenF32(bits).toDouble() else Sampling.uniformOpen(bits)
    }
    if (fn == "stratified" || fn == "latin_hypercube") return gridValue(fn, a, row, f32)
    val src = SplitMix64(part(row[1], 's', 0))
    return if (f32) lastOf(row[1], src) { draw32(fn, a, it) }.toDouble() else lastOf(row[1], src) { draw64(fn, a, it) }
}

private fun floatFile(file: String, f32: Boolean) {
    val eps = if (f32) Math.scalb(1.0, -23) else Math.scalb(1.0, -52)
    var count = 0
    for (r in rows("tests/fixtures/$file")) {
        val tag = "$file ${r[0]} ${r[1]} ${r[2]}"
        val a = doubles(r[2])
        count++
        val wantError = r[3] != "-"
        try {
            val y = floatValue(r, a, f32)
            if (wantError) {
                check(false, "$tag: no error, wanted ${r[3]}")
                continue
            }
            val o = r[4].toDouble()
            val bound = r[7].toDouble() * eps * r[6].toDouble()
            var ok = if (bound <= 0) y.toRawBits() == o.toRawBits() else abs(y - o) <= bound
            if (ok && r[8] != "-") {
                val x = r[8].toDouble()
                ok = abs(y - x) <= bound + abs(x - o)
            }
            check(ok, "$tag: got $y, expected $o")
        } catch (e: SamplingException) {
            check(wantError && errorMatches(r[3], e), "$tag: ${e.message} wanted ${r[3]}")
        }
    }
    check(count > 1000, "$file: only $count rows")
}

private fun weightedOffer(row: List<String>, src: RandomSource, f32: Boolean): LongArray {
    val k = part(row[1], 'k', 0).toInt()
    val w = doubles(row[2])
    val items = LongArray(k)
    val len = LongArray(1)
    val keys = DoubleArray(k)
    val keys32 = FloatArray(k)
    for (i in w.indices) {
        if (f32) Sampling.weightedReservoirOffer(items, keys32, len, i.toLong(), w[i].toFloat(), src)
        else Sampling.weightedReservoirOffer(items, keys, len, i.toLong(), w[i], src)
    }
    return items.copyOf(len[0].toInt())
}

private fun aliasValue(row: List<String>, src: RandomSource): LongArray {
    val weights = longs(row[2])
    val threshold = LongArray(weights.size)
    val alias = IntArray(weights.size)
    val total = Sampling.aliasBuild(weights, threshold, alias, IntArray(weights.size))
    if (row[0] == "alias_sample") {
        return longArrayOf(lastOf(row[1], src) { Sampling.aliasSample(threshold, alias, total, it) })
    }
    val got = LongArray(1 + 2 * weights.size)
    got[0] = total
    threshold.copyInto(got, 1)
    for (i in weights.indices) got[1 + weights.size + i] = alias[i].toLong() and 0xffffffffL
    return got
}

private fun integerValue(row: List<String>, src: RandomSource): LongArray {
    val fn = row[0]
    val f32 = row[1].startsWith("f32/")
    return when (fn) {
        "splitmix64" -> longArrayOf(src.nextU64(), src.nextU64(), src.nextU64(), src.nextU64())
        "uniform_below" -> {
            val n = row[2].toULong().toLong()
            longArrayOf(lastOf(row[1], src) { Sampling.uniformBelow(n, it) })
        }
        "shuffle" -> LongArray(row[2].toInt()) { it.toLong() }.also { Sampling.shuffleU64(it, src) }
        "bernoulli" -> {
            val p = number(row[2])
            longArrayOf(lastOf(row[1], src) {
                if (if (f32) Sampling.bernoulli(p.toFloat(), it) else Sampling.bernoulli(p, it)) 1L else 0L
            })
        }
        "geometric" -> {
            val p = number(row[2])
            longArrayOf(lastOf(row[1], src) {
                if (f32) Sampling.geometric(p.toFloat(), it) else Sampling.geometric(p, it)
            })
        }
        "bernoulli_ratio" -> {
            val nd = longs(row[2])
            longArrayOf(lastOf(row[1], src) { if (Sampling.bernoulliRatio(nd[0], nd[1], it)) 1L else 0L })
        }
        "choose_sorted" -> {
            val nk = longs(row[2])
            LongArray(nk[1].toInt()).also { Sampling.chooseSorted(nk[0], it, src) }
        }
        "reservoir_offer" -> {
            val nk = longs(row[2])
            val out = LongArray(nk[1].toInt())
            val seen = LongArray(1)
            for (item in 0 until nk[0]) Sampling.reservoirOffer(out, seen, item, src)
            out.copyOf(minOf(nk[0], nk[1]).toInt())
        }
        "weighted_reservoir_offer" -> weightedOffer(row, src, f32)
        "alias_build", "alias_sample" -> aliasValue(row, src)
        else -> throw IllegalArgumentException(fn)
    }
}

private fun integers() {
    var count = 0
    for (r in rows("tests/fixtures/integers.tsv")) {
        val tag = "integers ${r[0]} ${r[1]} ${r[2]}"
        val src = SplitMix64(part(r[1], 's', 0))
        val wantError = r[3] != "-"
        val want = longs(r[4])
        try {
            val got = integerValue(r, src)
            if (wantError) check(false, "$tag: no error, wanted ${r[3]}")
            else check(got.contentEquals(want), "$tag: got ${got.contentToString()} expected ${want.contentToString()}")
        } catch (e: SamplingException) {
            check(wantError && errorMatches(r[3], e), "$tag: ${e.message}")
        }
        count++
    }
    check(count > 450, "integers: only $count rows")
}

private fun vonMises() {
    val draws = 200_000
    val bound = 5.0 * 0.71 / sqrt(draws.toDouble())
    var count = 0
    for (c in rows("tests/fixtures/von_mises.tsv")) {
        val k = c[1].toDouble()
        val rng = SplitMix64(11)
        var sum = 0.0
        for (i in 0 until draws) {
            val x = Sampling.vonMises(concentration = k, source = rng)
            check(x > -Math.PI - 1e-12 && x <= Math.PI, "k $k: $x out of range")
            sum += cos(x)
        }
        check(abs(sum / draws - c[2].toDouble()) < bound, "k $k: mean cos ${sum / draws} expected ${c[2]}")
        count++
    }
    check(count >= 5, "only $count reference rows")
}

/** Names of the Kotlin functions, from the generated file. */
private fun kotlinNames(): List<String> =
    Regex("(?m)^    fun (\\w+)\\(").findAll(Files.readString(repoFile("kotlin/src/main/kotlin/com/ricemath/sampling/kotlin/Sampling.kt")))
        .map { it.groupValues[1] }.distinct().toList()

private fun snake(name: String): String = name.replace(Regex("([A-Z])")) { "_" + it.value.lowercase() }

private fun replay() {
    floatFile("values.tsv", false)
    floatFile("values_f32.tsv", true)
    integers()
    vonMises()
    val replayed = (rows("tests/fixtures/values.tsv") + rows("tests/fixtures/integers.tsv") +
        rows("tests/fixtures/von_mises.tsv")).map { it[0] }.toSet()
    for (name in kotlinNames()) {
        val s = snake(name).removeSuffix("_f32").removeSuffix("_u64")
        if (s !in replayed) println("no replay data: $name (the replay data have no row for it)")
    }
    finish("replay")
}

private fun coverage() {
    val header = Files.readString(repoFile("capi/include/ricemath_sampling.h"))
    val names = Regex("\\b(rm_sampling_\\w+)\\(").findAll(header).map { it.groupValues[1] }.distinct()
        .filter { it != "rm_sampling_next_u64" }.toList()
    check(names.isNotEmpty(), "the headers list no function")
    val have = kotlinNames().toSet()
    val reasons = rows("kotlin/not-in-this-package.tsv").filter { it.size > 1 && it[1].length > 10 }.map { it[0] }.toSet()
    for (c in names) {
        val base = c.removePrefix("rm_sampling_").removeSuffix("_f32")
        val name = base.split("_").mapIndexed { i, p -> if (i == 0) p else p.replaceFirstChar { it.uppercase() } }.joinToString("")
        check(name in have || c in reasons, "$c has no Kotlin function $name and no line in kotlin/not-in-this-package.tsv")
    }
    check(names.any { it.endsWith("_f32") }, "no f32 function found in the headers")
    finish("coverage")
}

private fun expectError(field: String, what: String, call: () -> Unit) {
    try {
        call()
        check(false, "$what gave no error")
    } catch (e: SamplingException) {
        check(e.kind() == ErrorKind.INVALID_INPUT && e.field() == field, "$what: $e")
    }
}

private fun errors() {
    val rng = SplitMix64(1)
    try {
        Sampling.exponential(rate = -1.0, source = rng)
        check(false, "exponential(-1) gave no error")
    } catch (e: SamplingException) {
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind ${e.kind()}")
        check(e.field() == "rate", "field ${e.field()}")
        check(e.argumentIndex() == 0, "argument ${e.argumentIndex()}")
        check(e.reason().isNotEmpty() && e.message!!.contains("rate"), "message ${e.message}")
    }
    expectError("threshold", "short threshold") {
        Sampling.aliasBuild(longArrayOf(3, 0, 1), LongArray(2), IntArray(3), IntArray(3))
    }
    expectError("w", "w = 0") { Sampling.reservoirSkipNext(3, doubleArrayOf(0.0), rng) }
    expectError("concentration", "vonMises(0, -1)") { Sampling.vonMises(0.0, -1.0, rng) }
    expectError("location", "vonMises(NaN, 1)") { Sampling.vonMises(Double.NaN, 1.0, rng) }
    val boom = IllegalStateException("boom")
    try {
        Sampling.standardNormal(RandomSource { throw boom })
        check(false, "the callback exception was lost")
    } catch (e: IllegalStateException) {
        check(e === boom, "another exception came back: $e")
    }
    val skip = Sampling.reservoirSkipNext(3, doubleArrayOf(0.5), rng)
    check(skip.slot < 3, "slot ${skip.slot}")
    check(!Sampling.normal(source = rng).isNaN(), "no value after the errors")
    check(Sampling.version().isNotEmpty(), "version")
    finish("errors")
}

private fun page() {
    val page = Files.readString(repoFile("kotlin/README.md"))
    val source = Files.readString(repoFile("kotlin/examples/Example.kt"))
    val output = Files.readString(Path.of(System.getProperty("example.output")))
    check(!page.contains("<!-- package: in preparation -->"), "the page says: in preparation")
    check(page.contains(source), "the example on the page is not kotlin/examples/Example.kt")
    check(page.contains("```text\n$output```"), "the output on the page differs: $output")
    for (name in kotlinNames()) check(page.contains("`$name`"), "the page has no line for $name")
    finish("page")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
