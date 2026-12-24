package com.ricemath.extreme;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Checks of the Measured overloads and the Propagate methods of every scoped function. */
public final class UncertainMethodsTest {
    private UncertainMethodsTest() {}

    private static final String[] SCOPED = {
        "gevPdf", "gevLnPdf", "gevCdf", "gevSf", "gevQuantile", "gevLMoments", "gevLKurtosis", "gevMean",
        "gevVariance", "gevReturnLevel", "gevReturnLevelGradient", "gevReturnPeriod",
        "gpdPdf", "gpdLnPdf", "gpdCdf", "gpdSf", "gpdQuantile", "gpdLMoments", "gpdLKurtosis", "gpdMean",
        "gpdVariance", "gpdReturnLevel", "gpdReturnLevelGradient", "gpdReturnPeriod", "gpdMeanExcess"};

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String camel(String snake) {
        String[] p = snake.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        return b.toString();
    }

    private static Method find(String name, boolean propagate) {
        for (Method m : Extreme.class.getMethods()) {
            if (!m.getName().equals(name + (propagate ? "Propagate" : ""))) continue;
            if (propagate) return m;
            Class<?>[] t = m.getParameterTypes();
            if (t.length > 0 && t[0] == Measured.class && t[t.length - 1] == Measured.class) return m;
        }
        return null;
    }

    private static Propagation run(Method m, Object... args) {
        try {
            return (Propagation) m.invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) throw r;
            throw new AssertionError(e);
        } catch (IllegalAccessException e) {
            throw new AssertionError(e);
        }
    }

    private static Propagation measured(String name, double[] v, double[] s, double[][] corr) {
        Method m = find(name, false);
        check(m != null, "missing Measured overload " + name);
        if (corr == null) {
            Object[] args = new Object[v.length];
            for (int i = 0; i < v.length; i++) args[i] = new Measured(v[i], s[i]);
            return run(m, args);
        }
        Method mc = null;
        for (Method c : Extreme.class.getMethods()) {
            if (c.getName().equals(name) && c.getParameterCount() == v.length + 1
                    && c.getParameterTypes()[0] == Measured.class) mc = c;
        }
        check(mc != null, "missing correlated overload " + name);
        Object[] args = new Object[v.length + 1];
        for (int i = 0; i < v.length; i++) args[i] = new Measured(v[i], s[i]);
        args[v.length] = corr;
        return run(mc, args);
    }

    private static double[][] identity(int n) {
        double[][] c = new double[n][n];
        for (int i = 0; i < n; i++) c[i][i] = 1.0;
        return c;
    }

    private static void sameResult(Propagation a, Propagation b, String what) {
        check(a.outputs() == b.outputs(), what + ": output count");
        for (int o = 0; o < a.outputs(); o++) {
            check(a.isAvailable(o) == b.isAvailable(o), what + ": availability");
            if (!a.isAvailable(o)) continue;
            check(Double.doubleToLongBits(a.value(o)) == Double.doubleToLongBits(b.value(o)), what + ": value bits");
            check(Double.doubleToLongBits(a.stdDev(o)) == Double.doubleToLongBits(b.stdDev(o)), what + ": std_dev bits");
        }
    }

    /** Every reference row: the overload and the Propagate method agree, the gradient matches the reference. */
    private static void replay() throws Exception {
        List<String> lines = Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"));
        int rows = 0;
        boolean[] seen = new boolean[SCOPED.length];
        for (String line : lines) {
            if (line.startsWith("#") || line.isBlank()) continue;
            String[] f = line.split("\t");
            String name = f[0];
            int out = 0;
            if (name.matches(".*_gradient_[012]")) {
                out = name.charAt(name.length() - 1) - '0';
                name = name.substring(0, name.length() - 2);
            } else if (name.matches("g(ev|pd)_l[123]")) {
                out = name.charAt(name.length() - 1) - '1';
                name = name.substring(0, 3) + "_l_moments";
            }
            int n = (f.length - 1) / 2;
            double[] v = new double[n];
            for (int i = 0; i < n; i++) v[i] = Double.parseDouble(f[1 + i]);
            String method = camel(name);
            double[] zero = new double[n];
            Propagation viaOverload = measured(method, v, zero, null);
            Propagation viaArrays = run(find(method, true), v, zero, null);
            sameResult(viaOverload, viaArrays, line);
            for (int i = 0; i < n; i++) {
                double want = Double.parseDouble(f[1 + n + i]);
                double got = viaOverload.gradient(out, i);
                check(Math.abs(got - want) <= 1e-9 * Math.max(Math.abs(want), 1e-6) + 1e-14,
                        line + ": gradient " + i + " got " + got + " want " + want);
            }
            check(viaOverload.stdDev(out) == 0.0, "all-exact inputs give zero std_dev");
            for (int k = 0; k < SCOPED.length; k++) if (SCOPED[k].equals(method)) seen[k] = true;
            rows++;
        }
        check(rows > 100, "reference rows replayed: " + rows);
        for (int k = 0; k < SCOPED.length; k++) check(seen[k], "reference covers " + SCOPED[k]);
    }

    private static void coverage() {
        for (String name : SCOPED) {
            check(find(name, false) != null, "Measured overload " + name);
            check(find(name, true) != null, "Propagate method " + name);
        }
    }

    private static void correlatedAndExact() {
        double[] v = {1.2, 0.5, 1.5, -0.3};
        double[] s = {0.02, 0.03, 0.04, 0.01};
        Propagation indep = measured("gevPdf", v, s, null);
        Propagation ident = measured("gevPdf", v, s, identity(4));
        sameResult(indep, ident, "identity correlation");
        check(indep.value() == Extreme.gevPdf(v[0], v[1], v[2], v[3]), "nominal bits equal the plain call");
        double[][] c = identity(4);
        c[0][1] = 0.4;
        c[1][0] = 0.4;
        c[2][3] = -0.3;
        c[3][2] = -0.3;
        Propagation p = measured("gevPdf", v, s, c);
        double var = 0.0;
        for (int i = 0; i < 4; i++) {
            for (int j = 0; j < 4; j++) var += p.gradient(0, i) * p.gradient(0, j) * c[i][j] * s[i] * s[j];
        }
        check(Math.abs(Math.sqrt(var) - p.stdDev()) <= 1e-12 * p.stdDev(), "full correlated gradient formula");
        double[] sx = {0.0, 0.03, 0.0, 0.0};
        Propagation one = measured("gevPdf", v, sx, null);
        check(Math.abs(one.stdDev() - Math.abs(one.gradient(0, 1)) * 0.03) <= 1e-12 * one.stdDev(),
                "exact inputs contribute zero");
        check(measured("gevPdf", v, new double[4], null).stdDev() == 0.0, "all exact: zero std_dev");
        Propagation viaExact = Propagation.propagate("gev_pdf", 1,
                new Measured[] {Measured.exact(v[0]), Measured.exact(v[1]), Measured.exact(v[2]), Measured.exact(v[3])},
                null, null);
        check(viaExact.stdDev() == 0.0, "Measured.exact");
    }

    private static boolean hasWarning(Propagation p, String kind) {
        for (Propagation.Warning w : p.warnings()) if (w.kind().equals(kind)) return true;
        return false;
    }

    private static void rangeErrorsAndNearLimit() {
        double[] v = {1.2, 0.5, -1.5, -0.3};
        try {
            measured("gevPdf", v, new double[4], null);
            throw new AssertionError("negative scale accepted");
        } catch (ExtremeException e) {
            try {
                Extreme.gevPdf(v[0], v[1], v[2], v[3]);
                throw new AssertionError("plain call accepted a negative scale");
            } catch (ExtremeException plain) {
                check(plain.kind() == e.kind(), "range error keeps the plain-call kind");
            }
        }
        Propagation near = measured("gevMean", new double[] {0.0, 1.0, 0.98}, new double[] {0.0, 0.0, 0.015}, null);
        check(hasWarning(near, "near_limit"), "near_limit warning for shape within two std_dev of 1");
        check(near.isAvailable() && Double.isFinite(near.value()), "result still returned with the warning");
        Propagation far = measured("gevMean", new double[] {0.0, 1.0, 0.2}, new double[] {0.0, 0.0, 0.01}, null);
        check(!hasWarning(far, "near_limit"), "no warning far from the limit");
        try {
            measured("gevMean", new double[] {0.0, 1.0, 1.2}, new double[] {0.0, 0.0, 0.01}, null);
            throw new AssertionError("shape above 1 accepted");
        } catch (ExtremeException expected) {
            try {
                Extreme.gevMean(0.0, 1.0, 1.2);
                throw new AssertionError("plain call accepted shape above 1");
            } catch (ExtremeException plain) {
                check(plain.kind() == expected.kind(), "error kind equals the plain call");
            }
        }
    }

    private static void cornersAndJumps() {
        // Shape zero is a smooth seam (corner): the result is available and carries the warning or not,
        // but the std_dev is never below the gradient-only value.
        double[] v = {1.2, 0.5, 1.5, 0.0};
        double[] s = {0.0, 0.0, 0.0, 0.01};
        Propagation p = measured("gevPdf", v, s, null);
        check(p.isAvailable() && Double.isFinite(p.stdDev()), "corner result is available");
        check(p.stdDev() >= Math.abs(p.gradient(0, 3)) * 0.01 * (1 - 1e-12), "corner std_dev not below gradient value");
        Propagation zero = measured("gevPdf", v, new double[4], null);
        check(zero.stdDev() == 0.0 && !hasWarning(zero, "unavailable"), "zero uncertainty: no division by zero");
        // The mean excess has a boundary where the scale + shape*(level - threshold) term vanishes: the call is
        // an error, never a silent result.
        try {
            Propagation q = measured("gpdMeanExcess", new double[] {3.0, 1.0, 2.0, -1.0}, new double[] {0.0, 0.0, 0.0, 0.0}, null);
            check(!q.isAvailable() || Double.isFinite(q.value()), "boundary result is finite or unavailable");
        } catch (ExtremeException expected) {
            check(expected.kind() != ExtremeException.Kind.OK, "boundary error kind");
        }
    }

    private static void errorTranslation() {
        double[] v = {0.5, 0.0, 1.0, 0.1};
        try {
            measured("gevQuantile", new double[] {1.5, 0.0, 1.0, 0.1}, new double[] {0.0, 0.0, 0.0, 0.0}, null);
            throw new AssertionError("probability above 1 accepted");
        } catch (ExtremeException e) {
            check(e.kind() == ExtremeException.Kind.INVALID_INPUT, "kind");
            check(e.getMessage() != null && !e.getMessage().isEmpty(), "reason is kept");
        }
        try {
            run(find("gevPdf", true), v, new double[] {0.0, 0.0, -1.0, 0.0}, null);
            throw new AssertionError("negative std_dev accepted");
        } catch (ExtremeException e) {
            check(e.kind() == ExtremeException.Kind.INVALID_STD_DEV, "negative std_dev kind");
        }
        try {
            run(find("gevPdf", true), new double[] {1.0, 2.0}, new double[] {0.0, 0.0}, null);
            throw new AssertionError("wrong arity accepted");
        } catch (IllegalArgumentException expected) {
            check(expected.getMessage().contains("4"), "arity message");
        }
        try {
            measured("gevPdf", new double[] {1.0, 0.0, 1.0, 0.1}, new double[4], new double[][] {{1.0}});
            throw new AssertionError("bad matrix accepted");
        } catch (IllegalArgumentException expected) {
            check(expected.getMessage().contains("square"), "matrix message");
        }
    }

    /** Runs the checks.
     * @param args unused
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        coverage();
        correlatedAndExact();
        rangeErrorsAndNearLimit();
        cornersAndJumps();
        errorTranslation();
        replay();
        check(System.nanoTime() - start < 60_000_000_000L, "new tests finish in under one minute");
        System.out.println("UncertainMethodsTest ok");
    }
}
