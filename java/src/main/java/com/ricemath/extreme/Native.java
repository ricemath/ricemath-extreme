package com.ricemath.extreme;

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
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.*;

final class Native {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ValueLayout SIZE = (ValueLayout) LINKER.canonicalLayouts().get("size_t");
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {}

    // FFM loads only the selected library; its handles live for the process lifetime.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_extreme_capi");
        String property = System.getProperty("ricemath.extreme.lib");
        String environment = System.getenv("RICEMATH_EXTREME_LIB");
        String selected = property != null ? property : environment;
        try {
            if (selected != null) {
                return SymbolLookup.libraryLookup(Path.of(selected).toAbsolutePath(), Arena.global());
            }
            String platform = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT)
                    .replaceAll("[^a-z0-9]+", "-") + "-" + System.getProperty("os.arch");
            for (String resource : List.of("/com/ricemath/extreme/native/" + platform + "/" + file,
                                          "/" + file)) {
                try (InputStream stream = Native.class.getResourceAsStream(resource)) {
                    if (stream != null) {
                        Path extracted = Files.createTempFile("ricemath-extreme-", "-" + file);
                        extracted.toFile().deleteOnExit();
                        Files.copy(stream, extracted, StandardCopyOption.REPLACE_EXISTING);
                        return SymbolLookup.libraryLookup(extracted, Arena.global());
                    }
                }
            }
            System.loadLibrary("ricemath_extreme_capi");
            return SymbolLookup.loaderLookup();
        } catch (IOException | RuntimeException | UnsatisfiedLinkError error) {
            UnsatisfiedLinkError failure = new UnsatisfiedLinkError("Cannot load " + file
                    + "; set -Dricemath.extreme.lib=/path/to/" + file
                    + " or RICEMATH_EXTREME_LIB (selected: " + selected + ")");
            failure.initCause(error);
            throw failure;
        }
    }

    private static MemoryLayout layout(char kind) {
        return switch (kind) {
            case 'd' -> JAVA_DOUBLE;
            case 'f' -> JAVA_FLOAT;
            case 's' -> SIZE;
            case 'i' -> JAVA_INT;
            default -> ADDRESS;
        };
    }

    // Descriptors are fixed by the typed wrappers and the checked C header.
    @SuppressWarnings("restricted")
    private static MethodHandle handle(String name, String signature, MemoryLayout result) {
        return HANDLES.computeIfAbsent(name, ignored -> {
            MemoryLayout[] args = new MemoryLayout[signature.length()];
            for (int i = 0; i < args.length; i++) args[i] = layout(signature.charAt(i));
            return LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(
                    () -> new UnsatisfiedLinkError("Missing C symbol " + name)),
                    FunctionDescriptor.of(result, args));
        });
    }

    private static Object invoke(MethodHandle handle, List<Object> args) {
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new AssertionError("Unexpected native invocation failure", error);
        }
    }

    // Only the two static, NUL-terminated metadata strings use this conversion.
    @SuppressWarnings("restricted")
    static String string(String name, Object... args) {
        MemorySegment pointer = (MemorySegment) invoke(handle(name, "i".repeat(args.length), ADDRESS),
                List.of(args));
        // The header guarantees these strings are static, NUL-terminated and not caller-owned.
        return pointer.reinterpret(256).getString(0);
    }

    static int integer(String name, int code) {
        return (int) invoke(handle(name, "i", JAVA_INT), List.of(code));
    }

    static void checkCov(Object cov) {
        int length = cov instanceof double[] a ? a.length : ((float[]) cov).length;
        if (length != 9) throw new IllegalArgumentException("cov must contain exactly nine values");
    }

    private static Object size(long value) {
        if (value < 0) throw new IllegalArgumentException("count must be nonnegative");
        if (SIZE.byteSize() == 8) return Long.valueOf(value);
        if (value < 0 || value > 0xffff_ffffL) {
            throw new IllegalArgumentException("count does not fit size_t");
        }
        return Integer.valueOf((int) value);
    }

    static Number[] call(String name, String kinds, int count, boolean narrow,
                         boolean countResult, Object... values) {
        try (Arena arena = Arena.ofConfined()) {
            List<Object> args = new ArrayList<>();
            StringBuilder signature = new StringBuilder();
            for (int i = 0; i < values.length; i++) {
                char kind = kinds.charAt(i);
                Object value = values[i];
                signature.append(kind);
                if (kind == 'p') {
                    int length;
                    MemorySegment copy;
                    if (value instanceof double[] a) {
                        length = a.length;
                        copy = arena.allocate(Math.max(1, length) * 8L, 8);
                        MemorySegment.copy(a, 0, copy, JAVA_DOUBLE, 0, length);
                    } else {
                        float[] a = (float[]) value;
                        length = a.length;
                        copy = arena.allocate(Math.max(1, length) * 4L, 4);
                        MemorySegment.copy(a, 0, copy, JAVA_FLOAT, 0, length);
                    }
                    args.add(copy);
                    if (i == 0) {
                        signature.append('s');
                        args.add(size(length));
                    }
                } else {
                    args.add(kind == 's' ? size(((Number) value).longValue()) : value);
                }
            }
            int width = countResult ? (int) SIZE.byteSize() : (narrow ? 4 : 8);
            MemorySegment output = arena.allocate((long) count * width, width);
            int pointers = name.contains("return_level_gradient") ? count : 1;
            for (int i = 0; i < pointers; i++) {
                signature.append('p');
                args.add(output.asSlice((long) i * width));
            }
            MemorySegment detail = arena.allocate(208, 8);
            signature.append('p');
            args.add(detail);
            int status = (int) invoke(handle("rm_extreme_" + name, signature.toString(), JAVA_INT), args);
            if (status != 0) throw new ExtremeException(detail);
            Number[] result = new Number[count];
            for (int i = 0; i < count; i++) {
                long offset = (long) i * width;
                if (countResult) {
                    result[i] = SIZE.byteSize() == 8 ? output.get(JAVA_LONG, offset)
                            : Integer.toUnsignedLong(output.get(JAVA_INT, offset));
                } else if (narrow) {
                    result[i] = output.get(JAVA_FLOAT, offset);
                } else {
                    result[i] = output.get(JAVA_DOUBLE, offset);
                }
            }
            return result;
        }
    }
}
