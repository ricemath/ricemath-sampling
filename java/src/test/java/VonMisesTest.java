import com.ricemath.sampling.ErrorKind;
import com.ricemath.sampling.Sampling;
import com.ricemath.sampling.SamplingException;
import java.io.IOException;
import java.nio.file.Files;
import java.util.List;
import java.util.Locale;

/** Checks vonMises against tests/fixtures/von_mises.tsv, a bad input and a callback that throws. */
public final class VonMisesTest {
    private static final int DRAWS = 200_000;

    private VonMisesTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        int rows = 0;
        double bound = 5.0 * 0.71 / Math.sqrt(DRAWS);
        for (String line : Files.readAllLines(Support.repoFile("tests/fixtures/von_mises.tsv"))) {
            if (line.isEmpty() || line.charAt(0) == '#') {
                continue;
            }
            String[] c = line.split("\t");
            double k = Double.parseDouble(c[1]);
            double mean = Double.parseDouble(c[2]);
            Support.SplitMix64 rng = new Support.SplitMix64(11);
            double sum = 0.0;
            for (int i = 0; i < DRAWS; i++) {
                double x = Sampling.vonMises(0.0, k, rng);
                Support.check(x > -Math.PI - 1e-12 && x <= Math.PI, "k " + k + ": " + x + " out of range");
                sum += Math.cos(x);
            }
            Support.check(Math.abs(sum / DRAWS - mean) < bound, "k " + k + ": mean cos " + sum / DRAWS + " expected " + mean);
            rows++;
        }
        Support.check(rows >= 5, "only " + rows + " reference rows");

        Support.SplitMix64 g = new Support.SplitMix64(3);
        float f = Sampling.vonMises(0.5f, 2.0f, g);
        Support.check(f > -3.1416f && f <= 3.1416f, "f32 range " + f);
        try {
            Sampling.vonMises(0.0, -1.0, g);
            Support.check(false, "vonMises(0, -1) gave no error");
        } catch (SamplingException e) {
            Support.check(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("concentration") && e.argumentIndex() == 1, "bad k: " + e);
        }
        try {
            Sampling.vonMises(Double.NaN, 1.0, g);
            Support.check(false, "vonMises(NaN, 1) gave no error");
        } catch (SamplingException e) {
            Support.check(e.field().equals("location") && e.argumentIndex() == 0, "bad location: " + e);
        }
        IllegalStateException boom = new IllegalStateException("boom");
        try {
            Sampling.vonMises(0.0, 1.0, () -> {
                throw boom;
            });
            Support.check(false, "the callback exception was lost");
        } catch (IllegalStateException e) {
            Support.check(e == boom, "another exception came back: " + e);
        }
        Support.check(Sampling.uniformBelow(10, g) < 10, "the library does not work after an error");

        Support.SplitMix64 seeded = new Support.SplitMix64(42);
        String line = String.format(Locale.ROOT, "VonMises: %.6f", Sampling.vonMises(0.0, 2.0, seeded));
        Support.check(Files.readString(Support.repoFile("java/README.md")).contains(line), "the output is not on the page: " + line);
        Support.finish("VonMisesTest");
    }
}
