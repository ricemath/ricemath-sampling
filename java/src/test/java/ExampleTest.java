import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

/** Checks that the example and its output in java/README.md are the ones that run. */
public final class ExampleTest {
    private ExampleTest() {
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        String page = Files.readString(Support.repoFile("java/README.md"));
        String source = Files.readString(Support.repoFile("java/examples/Example.java"));
        PrintStream old = System.out;
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        System.setOut(new PrintStream(bytes, true, StandardCharsets.UTF_8));
        try {
            Example.main(new String[0]);
        } finally {
            System.setOut(old);
        }
        String output = bytes.toString(StandardCharsets.UTF_8);
        Support.check(page.contains(source), "the example in java/README.md is not java/examples/Example.java");
        Support.check(page.contains("```text\n" + output + "```"), "the output in java/README.md differs: " + output);
        Support.finish("ExampleTest");
    }
}
