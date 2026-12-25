package com.ricemath.interp;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Loads the C library and makes the call handles. This is the only class that uses restricted methods:
 * each handle has the exact layout of one function of the header.
 */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.interp.lib";
    static final String ENVIRONMENT = "RICEMATH_INTERP_LIB";
    static final String LIBRARY = "ricemath_interp_capi";

    /** A struct that is passed by value. */
    record ByValue(MemorySegment segment, MemoryLayout layout) {
    }

    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static SymbolLookup lookup;

    private Native() {
    }

    static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    private static synchronized SymbolLookup lookup() {
        if (lookup == null) {
            lookup = load();
        }
        return lookup;
    }

    private static SymbolLookup load() {
        StringBuilder tried = new StringBuilder();
        String prop = System.getProperty(PROPERTY);
        String env = System.getenv(ENVIRONMENT);
        for (String path : new String[] {prop, env}) {
            if (path != null && !path.isBlank()) {
                try {
                    return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
                } catch (RuntimeException | UnsatisfiedLinkError e) {
                    tried.append(" cannot load ").append(path).append(';');
                }
            }
        }
        String platform = platform();
        try (InputStream in = Native.class.getResourceAsStream("/native/" + platform + "/" + fileName())) {
            if (in != null) {
                Path dir = Files.createTempDirectory("ricemath-interp-");
                Path file = dir.resolve(fileName());
                Arena arena = Arena.ofShared();
                try {
                    Files.copy(in, file);
                    SymbolLookup loaded = SymbolLookup.libraryLookup(file, arena);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        arena.close();
                        removeExtracted(file, dir);
                    }, "ricemath-interp-cleanup"));
                    return loaded;
                } catch (IOException | RuntimeException | Error e) {
                    arena.close();
                    removeExtracted(file, dir);
                    throw e;
                }
            }
        } catch (IOException | RuntimeException | UnsatisfiedLinkError e) {
            tried.append(" cannot load the library packed in the jar: ").append(e.getMessage()).append(';');
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (RuntimeException e) {
            tried.append(" not found on the system library path;");
        }
        throw new UnsatisfiedLinkError("cannot load the C library for platform " + platform + " (" + fileName()
                + "). Set the system property "
                + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the file " + fileName() + "."
                + tried);
    }

    private static String platform() {
        String os = System.getProperty("os.name", "unknown").toLowerCase(Locale.ROOT);
        if (os.startsWith("linux")) {
            os = "linux";
        } else if (os.startsWith("mac") || os.startsWith("darwin")) {
            os = "macos";
        } else if (os.startsWith("windows")) {
            os = "windows";
        }
        String arch = System.getProperty("os.arch", "unknown").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        // Only the fixed platform names may become resource path components.
        return os.replaceAll("[^a-z0-9_]", "_") + "-" + arch.replaceAll("[^a-z0-9_]", "_");
    }

    private static void removeExtracted(Path file, Path dir) {
        try {
            Files.deleteIfExists(file);
            Files.deleteIfExists(dir);
        } catch (IOException e) {
            // Retry at VM exit if a platform still holds the library open.
            dir.toFile().deleteOnExit();
            file.toFile().deleteOnExit();
        }
    }

    private static MemoryLayout layoutOf(Object arg) {
        if (arg instanceof MemorySegment) {
            return ValueLayout.ADDRESS;
        } else if (arg instanceof Double) {
            return ValueLayout.JAVA_DOUBLE;
        } else if (arg instanceof Float) {
            return ValueLayout.JAVA_FLOAT;
        } else if (arg instanceof Long) {
            return ValueLayout.JAVA_LONG;
        } else if (arg instanceof Integer) {
            return ValueLayout.JAVA_INT;
        } else if (arg instanceof ByValue b) {
            return b.layout();
        }
        throw new IllegalArgumentException("argument type " + arg.getClass());
    }

    /** Call a function that returns int32_t. */
    static int callInt(String name, Object... args) {
        MethodHandle h = HANDLES.computeIfAbsent(name, n -> {
            MemoryLayout[] layouts = new MemoryLayout[args.length];
            for (int i = 0; i < args.length; i++) {
                layouts[i] = layoutOf(args[i]);
            }
            MemorySegment symbol = lookup().find(n).orElseThrow(
                    () -> new UnsatisfiedLinkError("symbol " + n + " is missing in " + fileName()));
            return Linker.nativeLinker().downcallHandle(symbol,
                    FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        });
        Object[] real = args.clone();
        for (int i = 0; i < real.length; i++) {
            if (real[i] instanceof ByValue b) {
                real[i] = b.segment();
            }
        }
        try {
            return (Integer) h.invokeWithArguments(real);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    /** Call a function that returns a size_t (read as a long; the largest value reads as -1). */
    static long callLong(String name, Object... args) {
        MethodHandle h = HANDLES.computeIfAbsent(name, n -> {
            MemoryLayout[] layouts = new MemoryLayout[args.length];
            for (int i = 0; i < args.length; i++) {
                layouts[i] = layoutOf(args[i]);
            }
            MemorySegment symbol = lookup().find(n).orElseThrow(
                    () -> new UnsatisfiedLinkError("symbol " + n + " is missing in " + fileName()));
            return Linker.nativeLinker().downcallHandle(symbol,
                    FunctionDescriptor.of(ValueLayout.JAVA_LONG, layouts));
        });
        try {
            return (Long) h.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    /** Call a function that returns a static C string. */
    static String callString(String name, Object... args) {
        MethodHandle h = HANDLES.computeIfAbsent(name, n -> {
            MemoryLayout[] layouts = new MemoryLayout[args.length];
            for (int i = 0; i < args.length; i++) {
                layouts[i] = layoutOf(args[i]);
            }
            MemorySegment symbol = lookup().find(n).orElseThrow(
                    () -> new UnsatisfiedLinkError("symbol " + n + " is missing in " + fileName()));
            return Linker.nativeLinker().downcallHandle(symbol,
                    FunctionDescriptor.of(ValueLayout.ADDRESS, layouts));
        });
        try {
            MemorySegment s = (MemorySegment) h.invokeWithArguments(args);
            return s.reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }
}
