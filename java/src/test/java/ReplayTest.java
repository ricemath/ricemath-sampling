import com.ricemath.sampling.ErrorKind;
import com.ricemath.sampling.RandomSource;
import com.ricemath.sampling.Sampling;
import com.ricemath.sampling.SamplingException;
import java.util.Arrays;
import java.util.function.Supplier;

/** Replays the fixtures of tests/fixtures/ through the Java binding. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double draw64(String fn, double[] a, RandomSource r) {
        return switch (fn) {
            case "standard_normal" -> Sampling.standardNormal(r);
            case "normal" -> Sampling.normal(a[0], a[1], r);
            case "normal_tail" -> Sampling.normalTail(a[0], r);
            case "exponential" -> Sampling.exponential(a[0], r);
            case "weibull" -> Sampling.weibull(a[0], a[1], r);
            case "gumbel" -> Sampling.gumbel(a[0], a[1], r);
            case "logistic" -> Sampling.logistic(a[0], a[1], r);
            case "cauchy" -> Sampling.cauchy(a[0], a[1], r);
            case "pareto" -> Sampling.pareto(a[0], a[1], r);
            case "gamma" -> Sampling.gamma(a[0], a[1], r);
            case "beta" -> Sampling.beta(a[0], a[1], r);
            case "chi_squared" -> Sampling.chiSquared(a[0], r);
            case "student_t" -> Sampling.studentT(a[0], r);
            case "uniform_fine" -> Sampling.uniformFine(r);
            default -> throw new IllegalArgumentException(fn);
        };
    }

    private static float draw32(String fn, double[] d, RandomSource r) {
        float[] a = new float[d.length];
        for (int i = 0; i < a.length; i++) {
            a[i] = (float) d[i];
        }
        return switch (fn) {
            case "standard_normal" -> Sampling.standardNormalF32(r);
            case "normal" -> Sampling.normal(a[0], a[1], r);
            case "normal_tail" -> Sampling.normalTail(a[0], r);
            case "exponential" -> Sampling.exponential(a[0], r);
            case "weibull" -> Sampling.weibull(a[0], a[1], r);
            case "gumbel" -> Sampling.gumbel(a[0], a[1], r);
            case "logistic" -> Sampling.logistic(a[0], a[1], r);
            case "cauchy" -> Sampling.cauchy(a[0], a[1], r);
            case "pareto" -> Sampling.pareto(a[0], a[1], r);
            case "gamma" -> Sampling.gamma(a[0], a[1], r);
            case "beta" -> Sampling.beta(a[0], a[1], r);
            case "chi_squared" -> Sampling.chiSquared(a[0], r);
            case "student_t" -> Sampling.studentT(a[0], r);
            case "uniform_fine" -> Sampling.uniformFineF32(r);
            default -> throw new IllegalArgumentException(fn);
        };
    }

    private static boolean errorMatches(String want, SamplingException e) {
        if (want.startsWith("InvalidInput:")) {
            return e.kind() == ErrorKind.INVALID_INPUT && e.field().equals(want.substring(13));
        }
        return (want.equals("NoValue") && e.kind() == ErrorKind.NO_VALUE)
                || (want.equals("NoConvergence") && e.kind() == ErrorKind.NO_CONVERGENCE);
    }

    private static <T> T lastOf(String variant, java.util.function.Function<RandomSource, T> draw, RandomSource r) {
        T last = null;
        long n = Support.part(variant, 'i', 0) + 1;
        for (long i = 0; i < n; i++) {
            last = draw.apply(r);
        }
        return last;
    }

    private static void floatFile(String file, boolean f32) throws java.io.IOException {
        double eps = f32 ? 0x1p-23 : 0x1p-52;
        int count = 0;
        for (String[] r : Support.rows("tests/fixtures/" + file)) {
            String fn = r[0];
            String tag = file + " " + fn + " " + r[1] + " " + r[2];
            double[] a = Support.doubles(r[2]);
            long seed = Support.part(r[1], 's', 0);
            Supplier<Double> run;
            if (fn.equals("uniform_open")) {
                long bits = Long.parseUnsignedLong(r[1].substring(1));
                run = () -> f32 ? (double) Sampling.uniformOpenF32(bits) : Sampling.uniformOpen(bits);
            } else if (fn.equals("stratified") || fn.equals("latin_hypercube")) {
                int n = (int) a[0];
                int d = a.length > 1 ? (int) a[1] : 1;
                int idx = (int) Support.part(r[1], 'i', 0);
                run = () -> {
                    SplitMix64Holder g = new SplitMix64Holder(seed);
                    if (f32) {
                        float[] out = new float[n * d];
                        if (fn.equals("stratified")) {
                            Sampling.stratified(out, g.source);
                        } else {
                            Sampling.latinHypercube(n, out, new int[n], g.source);
                        }
                        return (double) out[idx];
                    }
                    double[] out = new double[n * d];
                    if (fn.equals("stratified")) {
                        Sampling.stratified(out, g.source);
                    } else {
                        Sampling.latinHypercube(n, out, new int[n], g.source);
                    }
                    return out[idx];
                };
            } else {
                run = () -> {
                    RandomSource src = new Support.SplitMix64(seed);
                    return f32 ? (double) lastOf(r[1], s -> draw32(fn, a, s), src)
                            : lastOf(r[1], s -> draw64(fn, a, s), src);
                };
            }
            count++;
            boolean wantError = !r[3].equals("-");
            try {
                double y = run.get();
                if (wantError) {
                    Support.check(false, tag + ": no error, wanted " + r[3]);
                    continue;
                }
                double o = Double.parseDouble(r[4]);
                double bound = Double.parseDouble(r[7]) * eps * Double.parseDouble(r[6]);
                boolean ok = bound <= 0 ? Double.doubleToRawLongBits(y) == Double.doubleToRawLongBits(o)
                        : Math.abs(y - o) <= bound;
                if (ok && !r[8].equals("-")) {
                    double x = Double.parseDouble(r[8]);
                    ok = Math.abs(y - x) <= bound + Math.abs(x - o);
                }
                Support.check(ok, tag + ": got " + y + ", expected " + o);
            } catch (SamplingException e) {
                Support.check(wantError && errorMatches(r[3], e), tag + ": " + e.getMessage() + " wanted " + r[3]);
            }
        }
        Support.check(count > 1000, file + ": only " + count + " rows");
    }

    private record SplitMix64Holder(RandomSource source) {
        SplitMix64Holder(long seed) {
            this(new Support.SplitMix64(seed));
        }
    }

    private static void integers() throws java.io.IOException {
        int count = 0;
        for (String[] r : Support.rows("tests/fixtures/integers.tsv")) {
            String fn = r[0];
            String tag = "integers " + fn + " " + r[1] + " " + r[2];
            long seed = Support.part(r[1], 's', 0);
            boolean f32 = r[1].startsWith("f32/");
            RandomSource src = new Support.SplitMix64(seed);
            boolean wantError = !r[3].equals("-");
            long[] want = Support.longs(r[4]);
            try {
                long[] got;
                switch (fn) {
                    case "splitmix64" -> got = new long[] {src.nextU64(), src.nextU64(), src.nextU64(), src.nextU64()};
                    case "uniform_below" -> {
                        long n = Long.parseUnsignedLong(r[2]);
                        got = new long[] {lastOf(r[1], s -> Sampling.uniformBelow(n, s), src)};
                    }
                    case "shuffle" -> {
                        long[] items = new long[Integer.parseInt(r[2])];
                        Arrays.setAll(items, i -> i);
                        Sampling.shuffleU64(items, src);
                        got = items;
                    }
                    case "bernoulli" -> {
                        double p = Support.number(r[2]);
                        got = new long[] {lastOf(r[1], s -> (f32 ? Sampling.bernoulli((float) p, s)
                                : Sampling.bernoulli(p, s)) ? 1L : 0L, src)};
                    }
                    case "geometric" -> {
                        double p = Support.number(r[2]);
                        got = new long[] {lastOf(r[1], s -> f32 ? Sampling.geometric((float) p, s)
                                : Sampling.geometric(p, s), src)};
                    }
                    case "bernoulli_ratio" -> {
                        long[] nd = Support.longs(r[2]);
                        got = new long[] {lastOf(r[1], s -> Sampling.bernoulliRatio(nd[0], nd[1], s) ? 1L : 0L, src)};
                    }
                    case "choose_sorted" -> {
                        long[] nk = Support.longs(r[2]);
                        long[] out = new long[(int) nk[1]];
                        Sampling.chooseSorted(nk[0], out, src);
                        got = out;
                    }
                    case "reservoir_offer" -> {
                        long[] nk = Support.longs(r[2]);
                        long[] out = new long[(int) nk[1]];
                        long[] seen = new long[1];
                        for (long item = 0; item < nk[0]; item++) {
                            Sampling.reservoirOffer(out, seen, item, src);
                        }
                        got = Arrays.copyOf(out, (int) Math.min(nk[0], nk[1]));
                    }
                    case "weighted_reservoir_offer" -> {
                        int k = (int) Support.part(r[1], 'k', 0);
                        double[] w = Support.doubles(r[2]);
                        long[] items = new long[k];
                        long[] len = new long[1];
                        double[] keys = new double[k];
                        float[] keys32 = new float[k];
                        for (int i = 0; i < w.length; i++) {
                            if (f32) {
                                Sampling.weightedReservoirOffer(items, keys32, len, i, (float) w[i], src);
                            } else {
                                Sampling.weightedReservoirOffer(items, keys, len, i, w[i], src);
                            }
                        }
                        got = Arrays.copyOf(items, (int) len[0]);
                    }
                    case "alias_build", "alias_sample" -> {
                        long[] weights = Support.longs(r[2]);
                        long[] threshold = new long[weights.length];
                        int[] alias = new int[weights.length];
                        long total = Sampling.aliasBuild(weights, threshold, alias, new int[weights.length]);
                        if (fn.equals("alias_build")) {
                            got = new long[1 + 2 * weights.length];
                            got[0] = total;
                            System.arraycopy(threshold, 0, got, 1, weights.length);
                            for (int i = 0; i < weights.length; i++) {
                                got[1 + weights.length + i] = Integer.toUnsignedLong(alias[i]);
                            }
                        } else {
                            got = new long[] {lastOf(r[1], s -> Sampling.aliasSample(threshold, alias, total, s), src)};
                        }
                    }
                    default -> throw new IllegalArgumentException(fn);
                }
                if (wantError) {
                    Support.check(false, tag + ": no error, wanted " + r[3]);
                } else {
                    Support.check(Arrays.equals(got, want), tag + ": got " + Arrays.toString(got)
                            + " expected " + Arrays.toString(want));
                }
            } catch (SamplingException e) {
                Support.check(wantError && errorMatches(r[3], e), tag + ": " + e.getMessage());
            }
            count++;
        }
        Support.check(count > 450, "integers: only " + count + " rows");
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws java.io.IOException when a fixture cannot be read
     */
    public static void main(String[] args) throws java.io.IOException {
        floatFile("values.tsv", false);
        floatFile("values_f32.tsv", true);
        integers();
        Support.finish("ReplayTest");
    }
}
