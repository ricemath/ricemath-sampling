import com.ricemath.sampling.Sampling;

/** Checks the loader error in a fresh VM with an unsupported platform. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Runs the unsupported-platform check.
     *
     * @param args the expected normalized platform
     */
    public static void main(String[] args) {
        try {
            Sampling.uniformOpen(0L);
            throw new AssertionError("unsupported platform loaded a library");
        } catch (UnsatisfiedLinkError e) {
            String message = e.getMessage();
            Support.check(message.contains(args[0]), "missing platform: " + message);
            Support.check(message.contains("ricemath.sampling.lib"), "missing property: " + message);
        }
        Support.finish("LoaderTest");
    }
}
