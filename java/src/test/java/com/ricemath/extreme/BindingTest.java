package com.ricemath.extreme;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Header coverage, native fixture replay, error details, loader and concurrency checks. */
public final class BindingTest {
    private BindingTest() {}

    private record Function(String name, Method method, List<String> inputs) {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String camel(String name) {
        String[] parts = name.split("_");
        StringBuilder result = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            result.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return result.toString();
    }

    private static boolean deferredNumberForm(String name, Set<String> names) {
        return List.of("_ratio", "_i64").stream().anyMatch(suffix ->
                name.endsWith(suffix) && names.contains(name.substring(0, name.length() - suffix.length())));
    }

    // Given each C declaration, when inspected, then it has a Java method or a documented exclusion.
    private static Map<String, Function> coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_extreme.h"));
        Matcher declarations = Pattern.compile(
                "(?:int32_t |const char \\*)(rm_extreme_(\\w+))\\(([^;]+)\\);").matcher(header);
        Map<String, Function> functions = new HashMap<>();
        Set<String> all = new HashSet<>();
        while (declarations.find()) check(all.add(declarations.group(2)), "duplicate C declaration");
        declarations.reset();
        check(deferredNumberForm("gev_pdf_ratio", Set.of("gev_pdf")), "paired ratio form");
        check(deferredNumberForm("gev_pdf_i64", Set.of("gev_pdf")), "paired integer form");
        check(!deferredNumberForm("unknown_ratio", all), "unpaired ratio must stay in coverage");
        check(!deferredNumberForm("gev_pdf_other", all), "unknown suffix must stay in coverage");
        Set<String> excluded = new HashSet<>();
        while (declarations.find()) {
            String name = declarations.group(2);
            if (deferredNumberForm(name, all)) {
                excluded.add(name);
                continue;
            }
            boolean narrow = name.endsWith("_f32");
            String base = name.replaceFirst("_f32$", "");
            List<Class<?>> types = new ArrayList<>();
            List<String> inputs = new ArrayList<>();
            if (!List.of("version", "error_kind", "error_kind_name").contains(base)) {
                for (String argument : declarations.group(3).split(", ")) {
                    Matcher field = Pattern.compile("(.+?)([a-z_][a-z_0-9]*)$").matcher(argument);
                    check(field.matches(), argument);
                    String type = field.group(1).trim(), fieldName = field.group(2);
                    if (fieldName.startsWith("out") || fieldName.equals("detail")
                            || fieldName.equals("data_len")) continue;
                    inputs.add(fieldName);
                    if (type.equals("size_t")) types.add(long.class);
                    else if (type.contains("*")) types.add(narrow ? float[].class : double[].class);
                    else types.add(narrow ? float.class : double.class);
                }
            } else if (!base.equals("version")) types.add(int.class);
            Method method = Extreme.class.getMethod(camel(base), types.toArray(Class<?>[]::new));
            check(method.getReturnType() != void.class, name);
            functions.put(name, new Function(base, method, inputs));
        }
        check(all.size() == functions.size() + excluded.size() && functions.size() > 100,
                "incomplete header coverage");
        check(!excluded.isEmpty(), "header must exercise number form exclusions");
        String page = Files.readString(Path.of("java/README.md"));
        check(page.contains("the forms of this language come with its own task")
                && page.contains("`_ratio` and `_i64`")
                && page.contains("plain C function exists"), "undocumented number form exclusions");
        check(Extreme.version().equals(version()), "version differs from Cargo.toml");
        for (int i = 0; i <= 6; i++) {
            check(Extreme.errorKind(i).ordinal() == i, "errorKind " + i);
            check(!Extreme.errorKindName(i).isBlank(), "errorKindName " + i);
        }
        check(Extreme.errorKind(257) == ExtremeException.Kind.INVALID_INPUT, "encoded kind");
        check(Extreme.errorKind(255) == ExtremeException.Kind.UNKNOWN_ERROR, "unknown kind");
        System.out.println("Java header coverage: " + functions.size() + " functions, "
                + excluded.size() + " documented number form exclusions");
        return functions;
    }

    private static String version() throws Exception {
        Matcher version = Pattern.compile("(?m)^version = \"([^\"]+)\"").matcher(
                Files.readString(Path.of("Cargo.toml")));
        check(version.find(), "no crate version");
        return version.group(1);
    }

    private static double[] decode(String text) {
        if (text.isEmpty()) return new double[0];
        return Arrays.stream(text.split(",")).mapToDouble(
                word -> Double.longBitsToDouble(Long.parseUnsignedLong(word, 16))).toArray();
    }

    private static Object array(double[] values, boolean narrow) {
        if (!narrow) return values;
        float[] result = new float[values.length];
        for (int i = 0; i < result.length; i++) result[i] = (float) values[i];
        return result;
    }

    private static Object[] arguments(Function function, double[] values, boolean narrow) {
        List<Object> args = new ArrayList<>();
        int offset = 0;
        // The repository stream puts numeric arguments and covariance first, sample data last.
        for (int i = 0; i < function.inputs().size(); i++) {
            String name = function.inputs().get(i);
            Class<?> type = function.method().getParameterTypes()[i];
            if (name.equals("data")) { args.add(null); continue; }
            if (name.equals("cov")) {
                args.add(array(Arrays.copyOfRange(values, offset, offset + 9), narrow)); offset += 9;
            } else {
                double value = values[offset++];
                if (type == long.class) args.add((long) value);
                else if (narrow) args.add((float) value);
                else args.add(value);
            }
        }
        if (function.inputs().contains("data")) {
            args.set(0, array(Arrays.copyOfRange(values, offset, values.length), narrow));
        } else check(offset == values.length, "unused stream arguments " + function.name());
        return args.toArray();
    }

    private static List<Double> flatten(Object value) throws Exception {
        if (value instanceof Number n) return List.of(n.doubleValue());
        List<Double> result = new ArrayList<>();
        if (value instanceof double[] a) for (double v : a) result.add(v);
        else if (value instanceof float[] a) for (float v : a) result.add((double) v);
        else {
            check(value.getClass().isRecord(), "result is not a value record");
            for (RecordComponent field : value.getClass().getRecordComponents()) {
                result.add(((Number) field.getAccessor().invoke(value)).doubleValue());
            }
        }
        return result;
    }

    // Given the same fixtures as the other bindings, when replayed, then every result bit agrees.
    private static void replay(Map<String, Function> functions, Path stream) throws Exception {
        String catalog = Files.readString(Path.of("wasm/src/lib.rs"))
                .split("pub const FUNCTION_NAMES:", 2)[1].split("\\];", 2)[0];
        List<String> names = Pattern.compile("c\"(\\w+)\"").matcher(catalog).results()
                .map(match -> match.group(1)).toList();
        Set<String> seen = new HashSet<>();
        int count = 0, end = -1;
        for (String line : Files.readAllLines(stream)) {
            check(end == -1, "row after END");
            if (line.startsWith("END ")) { end = Integer.parseInt(line.substring(4)); continue; }
            String[] fields = line.split("\t", -1);
            check(fields.length == 8 && fields[0].equals("R"), "invalid stream row");
            boolean narrow = fields[1].equals("f32");
            check(narrow || fields[1].equals("f64"), "bad width");
            String name = names.get(Integer.parseInt(fields[2])) + (narrow ? "_f32" : "");
            Function function = functions.get(name);
            check(function != null, "missing method " + name);
            seen.add(name);
            int expectedStatus = Integer.parseInt(fields[6]);
            try {
                Object value = function.method().invoke(null, arguments(function, decode(fields[4]), narrow));
                check(expectedStatus == 0, "expected an error " + line);
                List<Double> actual = flatten(value);
                double[] expected = decode(fields[5]);
                check(actual.size() == expected.length, "result length " + line);
                for (int i = 0; i < expected.length; i++) {
                    check(Double.doubleToRawLongBits(actual.get(i)) == Double.doubleToRawLongBits(expected[i]),
                            "result bits " + name + " " + fields[3] + " component " + i);
                }
            } catch (InvocationTargetException invocation) {
                check(invocation.getCause() instanceof ExtremeException, "unexpected failure " + invocation.getCause());
                ExtremeException error = (ExtremeException) invocation.getCause();
                check(error.detail().code() == expectedStatus, "status " + line + " got " + error);
                String field = error.detail().field().isEmpty() ? "-" : error.detail().field();
                check(field.equals(fields[7]), "field " + line);
                check(!error.detail().reason().isBlank(), "missing reason");
            }
            count++;
        }
        check(end == count && count > 10000, "missing or incorrect END");
        check(seen.size() == names.size() * 2, "replay must cover both widths of every function");
        System.out.println("Java fixture replay: " + count + " rows, equal bits");
    }

    // Given invalid input, when called, then details survive arena close and later calls succeed.
    private static void errors() throws Exception {
        ExtremeException saved;
        try {
            Extreme.gevPdf(Double.NaN, 0.0, 1.0, 0.0);
            throw new AssertionError("NaN accepted");
        } catch (ExtremeException error) { saved = error; }
        check(saved.kind() == ExtremeException.Kind.INVALID_INPUT && saved.position() == 0,
                "kind and C position");
        check(saved.detail().field().equals("x") && !saved.detail().reason().isBlank(), "copied strings");
        check(saved.getMessage().contains("INVALID_INPUT") && saved.getMessage().contains("foundValue"),
                "error message fields");
        try {
            Extreme.gevLogLikelihood(new double[] {1, Double.NaN}, 0.0, 1.0, 0.0);
            throw new AssertionError("bad sample accepted");
        } catch (ExtremeException error) {
            check(error.detail().field().equals("data"), "sample field");
            check(!error.detail().reason().isBlank(), "sample explanation");
        }
        try {
            Extreme.gevReturnLevelVariance(100.0, 0.0, 1.0, 0.0, new double[8]);
            throw new AssertionError("short covariance accepted");
        } catch (IllegalArgumentException expected) { check(expected.getMessage().contains("nine"), "cov length"); }
        try {
            Extreme.hillEstimator(new double[] {1, 2, 3}, -1);
            throw new AssertionError("negative count accepted");
        } catch (IllegalArgumentException expected) { check(expected.getMessage().contains("count"), "count"); }
        check(Extreme.gevCdf(0.0, 0.0, 1.0, 0.0) > 0, "process survives");
        var bytes = new java.io.ByteArrayOutputStream();
        try (var output = new java.io.ObjectOutputStream(bytes)) { output.writeObject(saved); }
        try (var input = new java.io.ObjectInputStream(new java.io.ByteArrayInputStream(bytes.toByteArray()))) {
            check(((ExtremeException) input.readObject()).detail().equals(saved.detail()), "serialized detail");
        }
        System.out.println("Java errors: copied details and recovery passed");
    }

    // Given four threads, when their confined calls overlap, then values and errors stay independent.
    private static void threads() throws Exception {
        CyclicBarrier barrier = new CyclicBarrier(4);
        try (var pool = Executors.newFixedThreadPool(4)) {
            List<Callable<Boolean>> work = new ArrayList<>();
            for (int thread = 0; thread < 4; thread++) {
                final double location = thread;
                work.add(() -> {
                    barrier.await(5, TimeUnit.SECONDS);
                    for (int i = 0; i < 100; i++) {
                        double result = Extreme.gpdMean(location, 2.0, 0.0);
                        check(result == location + 2.0, "cross-thread result");
                        try {
                            Extreme.gpdMean(location, -1.0, 0.0);
                            throw new AssertionError("cross-thread error missing");
                        } catch (ExtremeException error) {
                            check(error.detail().field().equals("scale"), "cross-thread detail");
                        }
                    }
                    return true;
                });
            }
            for (var result : pool.invokeAll(work, 10, TimeUnit.SECONDS)) check(result.get(), "thread result");
        }
        System.out.println("Java concurrency: four threads passed");
    }

    private static void child(String mode, String library, String... properties) throws Exception {
        childWithPath(mode, library, System.getProperty("java.class.path"), properties);
    }

    private static void childWithPath(String mode, String library, String classPath,
                                      String... properties) throws Exception {
        List<String> command = new ArrayList<>(List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED"));
        command.addAll(List.of(properties));
        command.addAll(List.of("-cp", classPath, BindingTest.class.getName(), mode));
        ProcessBuilder builder = new ProcessBuilder(command).inheritIO();
        builder.environment().remove("RICEMATH_EXTREME_LIB");
        if (library != null) builder.environment().put("RICEMATH_EXTREME_LIB", library);
        Process process = builder.start();
        boolean finished = process.waitFor(10, TimeUnit.SECONDS);
        if (!finished) process.destroyForcibly();
        check(finished && process.exitValue() == 0, "loader child " + mode);
    }

    // Given the user page, when checked, then every method and the runnable example are documented.
    private static void page(Map<String, Function> functions) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        for (Function function : functions.values()) {
            check(page.contains("### " + function.method().getName() + "\n"),
                    "undocumented method " + function.method().getName());
        }
        String example = Files.readString(Path.of("java/src/test/java/com/ricemath/extreme/Example.java"));
        example = "import com.ricemath.extreme.Extreme;\n\n" + example.split("\n\n", 2)[1];
        check(page.contains("```java\n" + example.stripTrailing() + "\n```"), "example source differs");
        check(page.contains("catch (com.ricemath.extreme.ExtremeException error)"), "missing error example");
        check(page.contains("## Release notes") && page.contains("<!-- user-page -->"), "page frame");
        check(page.contains("https://github.com/ricemath/ricemath-extreme/tree/main/java"), "source link");
        System.out.println("Java user page: all functions, runnable example and error example passed");
    }

    private static void loaders() throws Exception {
        String library = Path.of(System.getProperty("ricemath.extreme.lib")).toAbsolutePath().toString();
        child("version", library);
        child("version", "does-not-exist", "-Dricemath.extreme.lib=" + library);
        child("version", null, "-Djava.library.path=" + Path.of(library).getParent());
        child("missing", library, "-Dricemath.extreme.lib=does-not-exist");
        child("missing", null, "-Djava.library.path=does-not-exist");
        Path packed = Files.createTempFile(Path.of("target/java"), "packed-", ".jar");
        try (var jar = new java.util.jar.JarOutputStream(Files.newOutputStream(packed))) {
            jar.putNextEntry(new java.util.jar.JarEntry(System.mapLibraryName("ricemath_extreme_capi")));
            Files.copy(Path.of(library), jar);
            jar.closeEntry();
        }
        childWithPath("version", null, packed + java.io.File.pathSeparator
                + System.getProperty("java.class.path"), "-Djava.library.path=does-not-exist");
        System.out.println("Java loader: property, environment, packed jar, system path and missing-file diagnostics passed");
    }

    /** Run all checks from the repository root.
     * @param args path of the native fixture stream, or a loader child mode
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("version")) { check(Extreme.version().equals(version()), "loaded version"); return; }
        if (args[0].equals("missing")) {
            try { Extreme.version(); throw new AssertionError("missing library loaded"); }
            catch (UnsatisfiedLinkError error) {
                check(error.getMessage().contains("ricemath.extreme.lib")
                        && error.getMessage().contains(System.mapLibraryName("ricemath_extreme_capi")),
                        "missing-file diagnostic");
            }
            return;
        }
        long start = System.nanoTime();
        Map<String, Function> functions = coverage();
        replay(functions, Path.of(args[0]));
        errors();
        page(functions);
        threads();
        if (args.length < 2 || !args[1].equals("jar")) loaders();
        check(System.nanoTime() - start < TimeUnit.MINUTES.toNanos(1), "Java tests exceeded one minute");
        System.out.println("Java binding tests passed");
    }
}
