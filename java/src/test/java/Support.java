import com.ricemath.sampling.RandomSource;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Helpers of the plain Java tests: the test generator, the table reader and the failure list. */
final class Support {
    static final List<String> FAILURES = new ArrayList<>();

    private Support() {
    }

    /** The SplitMix64 generator that the fixtures of this repository use. */
    static final class SplitMix64 implements RandomSource {
        private long state;

        SplitMix64(long seed) {
            state = seed;
        }

        @Override
        public long nextU64() {
            state += 0x9e3779b97f4a7c15L;
            long z = state;
            z = (z ^ (z >>> 30)) * 0xbf58476d1ce4e5b9L;
            z = (z ^ (z >>> 27)) * 0x94d049bb133111ebL;
            return z ^ (z >>> 31);
        }
    }

    static Path repoFile(String relative) {
        Path dir = Path.of("").toAbsolutePath();
        while (dir != null && !Files.exists(dir.resolve("capi/include/ricemath_sampling.h"))) {
            dir = dir.getParent();
        }
        if (dir == null) {
            throw new IllegalStateException("run the tests inside the repository");
        }
        return dir.resolve(relative);
    }

    /** Reads the rows of a table file: tab separated, without comment lines and without the header. */
    static List<String[]> rows(String relative) throws IOException {
        List<String[]> out = new ArrayList<>();
        for (String line : Files.readAllLines(repoFile(relative))) {
            if (line.isEmpty() || line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            out.add(line.split("\t", -1));
        }
        return out;
    }

    static void check(boolean condition, String message) {
        if (!condition) {
            FAILURES.add(message);
        }
    }

    static void finish(String name) {
        if (FAILURES.isEmpty()) {
            System.out.println(name + ": ok");
            return;
        }
        System.out.println(name + ": " + FAILURES.size() + " failures");
        FAILURES.stream().limit(20).forEach(System.out::println);
        System.exit(1);
    }

    /** Returns the number after the letter of a variant part, for example 7 for "s7". */
    static long part(String variant, char letter, long fallback) {
        for (String p : variant.split("/")) {
            if (p.length() > 1 && p.charAt(0) == letter && p.substring(1).matches("[0-9]+")) {
                return Long.parseUnsignedLong(p.substring(1));
            }
        }
        return fallback;
    }

    /** Reads a number, with the words nan, inf and -inf of the fixtures. */
    static double number(String s) {
        return switch (s) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    static double[] doubles(String list) {
        if (list.equals("-") || list.isEmpty()) {
            return new double[0];
        }
        String[] p = list.split(",");
        double[] v = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            v[i] = number(p[i]);
        }
        return v;
    }

    static long[] longs(String list) {
        if (list.equals("-") || list.isEmpty()) {
            return new long[0];
        }
        String[] p = list.split(",");
        long[] v = new long[p.length];
        for (int i = 0; i < p.length; i++) {
            v[i] = Long.parseUnsignedLong(p[i]);
        }
        return v;
    }
}
