import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermissions;

/** Given a jar, when the replay runs, then it extracts one private platform library. */
public final class JarTest {
    private JarTest() {
    }

    /**
     * Run the replay and inspect the process's otherwise empty temporary directory.
     *
     * @param args fixture directory
     * @throws Exception if the replay or the filesystem check fails
     */
    public static void main(String[] args) throws Exception {
        Check.ok(System.getProperty("ricemath.interp.lib") == null, "no library property");
        Check.ok(System.getenv("RICEMATH_INTERP_LIB") == null, "no library environment override");
        ReplayTest.main(args);
        Path root = Path.of(System.getProperty("java.io.tmpdir"));
        try (var dirs = Files.list(root)) {
            var extracted = dirs.toList();
            Check.ok(extracted.size() == 1, "exactly one extraction directory: " + extracted);
            Path dir = extracted.getFirst();
            Check.ok(dir.getFileName().toString().startsWith("ricemath-interp-"), "temporary directory name");
            Check.ok(Files.isRegularFile(dir.resolve(System.mapLibraryName("ricemath_interp_capi"))),
                    "the library was extracted from the jar");
            if (Files.getFileStore(dir).supportsFileAttributeView("posix")) {
                Check.ok(Files.getPosixFilePermissions(dir).equals(PosixFilePermissions.fromString("rwx------")),
                        "the directory is private");
            }
        }
        Check.finish("JarTest");
    }
}
