import com.ricemath.interp.Interp;
import java.io.IOException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Lists the functions of the header; each needs a Java method or a name on the "No Java method:" line of
 * the page. Usage: CoverageTest HEADER PAGE.
 */
public final class CoverageTest {
    private CoverageTest() {
    }

    static String camel(String snake) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return b.toString();
    }

    /**
     * Run the check.
     *
     * @param args the header file and the page
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of(args[0]));
        String page = Files.readString(Path.of(args[1]));
        Set<String> excluded = new HashSet<>();
        Matcher ex = Pattern.compile("(?m)^No Java method: *(.+)$").matcher(page);
        if (ex.find() && !ex.group(1).trim().equalsIgnoreCase("none")) {
            for (String n : ex.group(1).split(",")) {
                excluded.add(n.trim().replaceAll("\\.$", ""));
            }
        }
        Set<String> methods = new HashSet<>();
        for (Method m : Interp.class.getMethods()) {
            if (Modifier.isStatic(m.getModifiers())) {
                methods.add(m.getName());
            }
        }
        Matcher fn = Pattern.compile("(?m)^(?:int32_t|const char \\*) rm_interp_(\\w+)\\(").matcher(header);
        int count = 0;
        while (fn.find()) {
            count++;
            String name = fn.group(1);
            // The number forms of this language come with their own task.
            String numberBase = name.replaceFirst("_(ratio|i64)$", "");
            if (!numberBase.equals(name) && methods.contains(camel(numberBase))) {
                continue;
            }
            String base = name.endsWith("_f32") ? name.substring(0, name.length() - 4) : name;
            Check.ok(methods.contains(camel(base)) || excluded.contains(name),
                    "rm_interp_" + name + " has no method " + camel(base) + " and no reason on the page");
            if (name.endsWith("_f32")) {
                long overloads = java.util.Arrays.stream(Interp.class.getMethods())
                        .filter(m -> m.getName().equals(camel(base))).count();
                Check.ok(overloads >= 2 || excluded.contains(name), name + ": no float overload");
            }
        }
        Check.ok(count >= 30, "functions found in the header: " + count);
        System.out.println("header functions: " + count);
        Check.finish("CoverageTest");
    }
}
