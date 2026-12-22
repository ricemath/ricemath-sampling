package com.ricemath.sampling;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;

/** The link to the C library: the loader, the buffers and the error detail. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.sampling.lib";
    static final String VARIABLE = "RICEMATH_SAMPLING_LIB";
    static final long DETAIL_SIZE = 208;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LOOKUP = load();
    private static final MethodHandle KIND = handle("rm_sampling_error_kind",
            FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));

    private Native() {
    }

    static String fileName() {
        return System.mapLibraryName("ricemath_sampling_capi");
    }

    private static SymbolLookup load() {
        String named = System.getProperty(PROPERTY);
        if (named == null || named.isEmpty()) {
            named = System.getenv(VARIABLE);
        }
        if (named != null && !named.isEmpty()) {
            return SymbolLookup.libraryLookup(Path.of(named), Arena.global());
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                try {
                    return SymbolLookup.libraryLookup(fileName(), Arena.global());
                } catch (IllegalArgumentException e) {
                    throw missing(platform, "jar resource " + resource + " is absent", e);
                }
            }
            Path dir = Files.createTempDirectory("ricemath-sampling-");
            Path file = dir.resolve(fileName());
            Arena arena = Arena.ofShared();
            // Close the lookup before deleting the DLL: Windows locks loaded libraries.
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                arena.close();
                try {
                    Files.deleteIfExists(file);
                    Files.deleteIfExists(dir);
                } catch (IOException e) {
                    file.toFile().deleteOnExit();
                    dir.toFile().deleteOnExit();
                }
            }, "ricemath-sampling-cleanup"));
            Files.copy(in, file);
            return SymbolLookup.libraryLookup(file, arena);
        } catch (IOException | IllegalArgumentException e) {
            throw missing(platform, "cannot extract or load " + resource, e);
        }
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
            case "amd64", "x86_64", "x64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    private static UnsatisfiedLinkError missing(String platform, String reason, Exception cause) {
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Native library for " + platform + ": " + reason
                + ". Set the system property " + PROPERTY + " or the environment variable " + VARIABLE
                + " to the path of " + fileName() + ".");
        error.initCause(cause);
        return error;
    }

    static MethodHandle handle(String name, FunctionDescriptor descriptor) {
        MemorySegment symbol = LOOKUP.find(name).orElseThrow(() -> new UnsatisfiedLinkError(
                "The library does not have the function " + name + ". Check the file " + fileName()
                        + " that the property " + PROPERTY + " names."));
        return LINKER.downcallHandle(symbol, descriptor);
    }

    static Linker linker() {
        return LINKER;
    }

    static RuntimeException unexpected(Throwable t) {
        if (t instanceof RuntimeException r) {
            return r;
        }
        if (t instanceof Error e) {
            throw e;
        }
        return new IllegalStateException(t);
    }

    static MemorySegment detail(Arena arena) {
        return arena.allocate(DETAIL_SIZE, 8);
    }

    /** Throws the Java exception for a status code that is not 0. */
    static void check(int code, MemorySegment detail) {
        if (code == 0) {
            return;
        }
        int kindNumber;
        try {
            kindNumber = (int) KIND.invokeExact(code);
        } catch (Throwable t) {
            throw unexpected(t);
        }
        int position = (code >> 8) - 1;
        throw new SamplingException(ErrorKind.fromNumber(kindNumber), position,
                detail.get(ValueLayout.JAVA_INT, 4), detail.get(ValueLayout.JAVA_LONG, 8),
                detail.get(ValueLayout.JAVA_LONG, 16), detail.get(ValueLayout.JAVA_LONG, 24),
                detail.get(ValueLayout.JAVA_DOUBLE, 32), detail.get(ValueLayout.JAVA_DOUBLE, 40),
                text(detail, 48, 32), text(detail, 80, 128));
    }

    private static String text(MemorySegment seg, long offset, int max) {
        int n = 0;
        while (n < max && seg.get(ValueLayout.JAVA_BYTE, offset + n) != 0) {
            n++;
        }
        byte[] bytes = new byte[n];
        MemorySegment.copy(seg, ValueLayout.JAVA_BYTE, offset, bytes, 0, n);
        return new String(bytes, StandardCharsets.UTF_8);
    }

    static MemorySegment in(Arena a, double[] v) {
        MemorySegment s = a.allocate(Math.max(1L, 8L * v.length), 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_DOUBLE, 0, v.length);
        return s;
    }

    static MemorySegment in(Arena a, float[] v) {
        MemorySegment s = a.allocate(Math.max(1L, 4L * v.length), 4);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_FLOAT, 0, v.length);
        return s;
    }

    static MemorySegment in(Arena a, long[] v) {
        MemorySegment s = a.allocate(Math.max(1L, 8L * v.length), 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_LONG, 0, v.length);
        return s;
    }

    static MemorySegment in(Arena a, int[] v) {
        MemorySegment s = a.allocate(Math.max(1L, 4L * v.length), 4);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_INT, 0, v.length);
        return s;
    }

    static void back(MemorySegment s, double[] v) {
        MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0, v, 0, v.length);
    }

    static void back(MemorySegment s, float[] v) {
        MemorySegment.copy(s, ValueLayout.JAVA_FLOAT, 0, v, 0, v.length);
    }

    static void back(MemorySegment s, long[] v) {
        MemorySegment.copy(s, ValueLayout.JAVA_LONG, 0, v, 0, v.length);
    }

    static void back(MemorySegment s, int[] v) {
        MemorySegment.copy(s, ValueLayout.JAVA_INT, 0, v, 0, v.length);
    }

    static void one(Object array, int length, String name) {
        if (array == null || length < 1) {
            throw new IllegalArgumentException(name + " must be an array with one element");
        }
    }
}
