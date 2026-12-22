import com.ricemath.sampling.RandomSource;
import com.ricemath.sampling.Sampling;
import com.ricemath.sampling.SamplingException;
import java.util.Arrays;

public final class Example {
    private Example() {
    }

    public static void main(String[] args) {
        // A small random source (SplitMix64). In real work, use a generator of good quality.
        long[] state = {42L};
        RandomSource source = () -> {
            state[0] += 0x9e3779b97f4a7c15L;
            long z = state[0];
            z = (z ^ (z >>> 30)) * 0xbf58476d1ce4e5b9L;
            z = (z ^ (z >>> 27)) * 0x94d049bb133111ebL;
            return z ^ (z >>> 31);
        };

        System.out.println("normal: " + Sampling.normal(10.0, 2.0, source));
        System.out.println("exponential: " + Sampling.exponential(0.5, source));
        long[] items = {0, 1, 2, 3, 4, 5};
        Sampling.shuffleU64(items, source);
        System.out.println("shuffled: " + Arrays.toString(items));
        try {
            Sampling.exponential(-1.0, source);
        } catch (SamplingException e) {
            System.out.println("error: " + e.kind() + " in " + e.field() + ": " + e.reason());
        }
    }
}
