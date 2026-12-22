import com.ricemath.sampling.Sampling;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Checks that 4 threads give the same results as one thread. */
public final class ThreadTest {
    private ThreadTest() {
    }

    private static double[] run(long seed) {
        Support.SplitMix64 rng = new Support.SplitMix64(seed);
        double[] out = new double[2000];
        for (int i = 0; i < out.length; i++) {
            out[i] = i % 2 == 0 ? Sampling.gamma(2.5, 1.0, rng) : Sampling.normal(0.0, 1.0, rng);
        }
        return out;
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws Exception when a thread fails
     */
    public static void main(String[] args) throws Exception {
        double[][] single = new double[4][];
        for (int t = 0; t < 4; t++) {
            single[t] = run(100 + t);
        }
        ExecutorService pool = Executors.newFixedThreadPool(4);
        try {
            List<Future<double[]>> jobs = new ArrayList<>();
            for (int t = 0; t < 4; t++) {
                long seed = 100 + t;
                jobs.add(pool.submit(() -> {
                    double[] last = null;
                    for (int round = 0; round < 5; round++) {
                        last = run(seed);
                    }
                    return last;
                }));
            }
            for (int t = 0; t < 4; t++) {
                Support.check(java.util.Arrays.equals(single[t], jobs.get(t).get()), "thread " + t + " differs");
            }
        } finally {
            pool.shutdown();
        }
        Support.finish("ThreadTest");
    }
}
