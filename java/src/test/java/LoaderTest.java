import com.ricemath.sampling.Sampling;

/** Checks the loader error in a fresh VM with an unsupported platform. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Runs the unsupported-platform check.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        java.lang.foreign.Linker.nativeLinker();
        System.setProperty("os.name", "Linux");
        System.setProperty("os.arch", "unsupported");
        try {
            Sampling.uniformOpen(0L);
            throw new AssertionError("unsupported platform loaded a library");
        } catch (UnsatisfiedLinkError e) {
            String message = e.getMessage();
            Support.check(message.contains("linux-unsupported"), "missing platform: " + message);
            Support.check(message.contains("ricemath.sampling.lib"), "missing property: " + message);
        }
        Support.finish("LoaderTest");
    }
}
