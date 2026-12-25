import com.ricemath.sampling.ErrorKind;
import com.ricemath.sampling.Sampling;
import com.ricemath.sampling.SamplingException;
import java.io.IOException;

/** Compares the mean of cos of vonMises with tests/fixtures/von_mises.tsv and checks invalid input. */
public final class VonMisesTest {
    private VonMisesTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws IOException when the table cannot be read
     */
    public static void main(String[] args) throws IOException {
        final int n = 20000;
        for (String[] row : Support.rows("tests/fixtures/von_mises.tsv")) {
            double k = Double.parseDouble(row[1]);
            if (k < 0.3 || k > 20) {
                continue;
            }
            double want = Double.parseDouble(row[2]);
            for (boolean narrow : new boolean[] {false, true}) {
                Support.SplitMix64 rng = new Support.SplitMix64(7);
                double[] c = new double[n];
                double sum = 0;
                for (int i = 0; i < n; i++) {
                    double x = narrow ? Sampling.vonMises(0.7f, (float) k, rng) : Sampling.vonMises(0.7, k, rng);
                    c[i] = Math.cos(x - 0.7);
                    sum += c[i];
                }
                double mean = sum / n;
                double ss = 0;
                for (double v : c) {
                    ss += (v - mean) * (v - mean);
                }
                double se = Math.sqrt(ss / (n - 1) / n);
                double tol = 5 * se + (narrow ? 1e-4 : 0);
                Support.check(Math.abs(mean - want) <= tol, "vonMises k=" + k + " narrow=" + narrow + ": " + mean + " want " + want);
            }
        }
        try {
            Sampling.vonMises(0.0, -1.0, new Support.SplitMix64(1));
            Support.check(false, "vonMises(0, -1) gave no error");
        } catch (SamplingException e) {
            Support.check(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("concentration"), "error " + e);
        }
        IllegalStateException boom = new IllegalStateException("boom");
        try {
            Sampling.vonMises(0.0, 1.0, () -> {
                throw boom;
            });
            Support.check(false, "a throwing source gave no error");
        } catch (IllegalStateException e) {
            Support.check(e == boom, "the exception of the source changed");
        }
        Support.finish("VonMisesTest");
    }
}
