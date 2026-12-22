import com.ricemath.sampling.Sampling;

/** Checks the loader error in a fresh VM with an unsupported platform. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Runs the unsupported-platform check.
     *
     * @param args the platform case
     */
    public static void main(String[] args) {
        java.lang.foreign.Linker.nativeLinker();
        String os = switch (args[0]) {
            case "linux" -> "Linux";
            case "macos" -> "Mac OS X";
            case "windows" -> "Windows 11";
            default -> "Unknown";
        };
        System.setProperty("os.name", os);
        System.setProperty("os.arch", "unsupported");
        try {
            Sampling.uniformOpen(0L);
            throw new AssertionError("unsupported platform loaded a library");
        } catch (UnsatisfiedLinkError e) {
            String message = e.getMessage();
            Support.check(message.contains(args[0] + "-unsupported"), "missing platform: " + message);
            Support.check(message.contains("ricemath.sampling.lib"), "missing property: " + message);
        }
        Support.finish("LoaderTest");
    }
}
