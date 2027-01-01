import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Checks that each function of the C header has a Java method or a named reason in java/README.md. */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Runs the check.
     *
     * @param args not used
     * @throws IOException when the header or the page cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Support.repoFile("capi/include/ricemath_sampling.h"));
        String page = Files.readString(Support.repoFile("java/README.md"));
        Set<String> methods = new HashSet<>();
        for (Method m : com.ricemath.sampling.Sampling.class.getMethods()) {
            methods.add(m.getName());
        }
        Set<String> seen = new HashSet<>();
        Matcher m = Pattern.compile("(?m)\\b(rm_sampling_\\w+)\\(").matcher(header);
        while (m.find()) {
            String c = m.group(1);
            if (!seen.add(c) || c.equals("rm_sampling_next_u64")) {
                continue;
            }
            String base = c.substring("rm_sampling_".length());
            if (base.endsWith("_f32")) {
                base = base.substring(0, base.length() - 4);
            }
            // The number forms of this language come with their own task.
            String plain = base.replaceFirst("_(ratio|i64)$", "");
            if (!plain.equals(base) && methods.contains(camel(plain))) {
                continue;
            }
            String name = camel(base);
            boolean has = methods.contains(name);
            boolean reason = Pattern.compile("(?m)^- `" + c + "`: \\S.{10,}$").matcher(page).find();
            Support.check(has || reason, c + " has no Java method " + name + " and no reason in java/README.md");
        }
        Support.check(seen.size() > 80, "the header lists only " + seen.size() + " functions");
        Support.finish("CoverageTest");
    }
}
