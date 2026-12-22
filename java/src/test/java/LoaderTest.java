import com.ricemath.interp.Interp;

/** With a library file that does not exist, the message names the property and the expected file name. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Run the check; start it with a bad value of ricemath.interp.lib.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        try {
            Interp.version();
            Check.fail("the library loaded");
        } catch (UnsatisfiedLinkError e) {
            String m = e.getMessage();
            if (args.length > 0) {
                Check.ok(m.contains("unavailable-unknown"), "message names the platform: " + m);
            }
            Check.ok(m.contains("ricemath.interp.lib"), "message names the property: " + m);
            Check.ok(m.contains("RICEMATH_INTERP_LIB"), "message names the variable: " + m);
            Check.ok(m.contains(System.mapLibraryName("ricemath_interp_capi")), "message names the file: " + m);
        }
        Check.finish("LoaderTest");
    }
}
