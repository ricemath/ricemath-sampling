import com.ricemath.sampling.ErrorKind;
import com.ricemath.sampling.Sampling;
import com.ricemath.sampling.SamplingException;

/** Checks the errors: input that the C library rejects, and a callback that throws. */
public final class ErrorTest {
    private ErrorTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Support.SplitMix64 rng = new Support.SplitMix64(1);
        try {
            Sampling.exponential(-1.0, rng);
            Support.check(false, "exponential(-1) gave no error");
        } catch (SamplingException e) {
            Support.check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            Support.check(e.field().equals("rate"), "field " + e.field());
            Support.check(e.argumentIndex() == 0, "argument " + e.argumentIndex());
            Support.check(!e.reason().isEmpty() && e.getMessage().contains("rate"), "message " + e.getMessage());
        }
        try {
            Sampling.aliasBuild(new long[] {3, 0, 1}, new long[2], new int[3], new int[3]);
            Support.check(false, "short threshold gave no error");
        } catch (SamplingException e) {
            Support.check(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("threshold"), "short: " + e);
            Support.check(e.hasExpected() && e.hasFound() && e.expected() == 3 && e.found() == 2, "lengths: " + e);
        }
        try {
            Sampling.reservoirSkipNext(3, new double[] {0.0}, rng);
            Support.check(false, "w = 0 gave no error");
        } catch (SamplingException e) {
            Support.check(e.field().equals("w"), "w: " + e);
        }
        IllegalStateException boom = new IllegalStateException("boom");
        try {
            Sampling.standardNormal(() -> {
                throw boom;
            });
            Support.check(false, "the callback exception was lost");
        } catch (IllegalStateException e) {
            Support.check(e == boom, "another exception came back: " + e);
        }
        // The process lives and the library still works after both kinds of error.
        double x = Sampling.normal(0.0, 1.0, rng);
        Support.check(!Double.isNaN(x), "no value after the errors");
        Support.check(!Sampling.version().isEmpty(), "version");
        try {
            Sampling.uniformBelow(0, rng);
            Support.check(false, "uniformBelow(0) gave no error");
        } catch (SamplingException e) {
            Support.check(e.kind() == ErrorKind.INVALID_INPUT, "uniformBelow: " + e);
        }
        Support.finish("ErrorTest");
    }
}
