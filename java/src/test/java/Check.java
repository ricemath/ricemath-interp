import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.InterpException;

/** Small helpers for the test programs. */
final class Check {
    private static int failures;

    private Check() {
    }

    static void ok(boolean condition, String what) {
        if (!condition) {
            failures++;
            System.err.println("FAIL: " + what);
        }
    }

    static void fail(String what) {
        ok(false, what);
    }

    /** Run a call that must throw an InterpException of the given kind; return the exception. */
    static InterpException expect(ErrorKind kind, String what, Runnable call) {
        try {
            call.run();
        } catch (InterpException e) {
            ok(e.kind() == kind, what + ": expected " + kind + ", got " + e.kind());
            return e;
        }
        fail(what + ": no exception");
        return null;
    }

    /** End the program: exit 1 when a check failed. */
    static void finish(String name) {
        if (failures > 0) {
            System.err.println(name + ": " + failures + " failures");
            System.exit(1);
        }
        System.out.println(name + ": ok");
    }
}
