package com.ricemath.extreme;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Checks of Measured, the propagation bridge, warnings and output availability. */
public final class MeasuredTest {
    private MeasuredTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void constructors() {
        Measured m = new Measured(1.5, 0.25);
        check(m.value() == 1.5 && m.stdDev() == 0.25, "constructor keeps value and std_dev");
        Measured e = Measured.exact(-3.0);
        check(e.value() == -3.0 && e.stdDev() == 0.0, "exact has zero std_dev");
    }

    private static void invalidStdDev() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("accepted " + bad);
            } catch (ExtremeException error) {
                check(error.kind() == ExtremeException.Kind.INVALID_STD_DEV, "kind for " + bad);
                check("std_dev".equals(error.detail().field()), "field for " + bad);
            }
        }
    }

    private static void bridge() {
        double[] x = {0.5, 0.0, 1.0, 0.1};
        double[] s = {0.01, 0.02, 0.03, 0.01};
        Measured[] inputs = new Measured[4];
        for (int i = 0; i < 4; i++) inputs[i] = new Measured(x[i], s[i]);
        Propagation r = Propagation.propagate("gev_pdf", 1, inputs, null, null);
        check(r.outputs() == 1 && r.isAvailable(), "one available output");
        check(r.value() == Extreme.gevPdf(x[0], x[1], x[2], x[3]), "value equals the plain call");
        check(r.stdDev() > 0.0 && Double.isFinite(r.stdDev()), "std_dev is finite and positive");
        double var = 0.0;
        for (int i = 0; i < 4; i++) var += r.gradient(0, i) * r.gradient(0, i) * s[i] * s[i];
        check(Math.abs(Math.sqrt(var) - r.stdDev()) <= 1e-12 * r.stdDev(), "independent inputs: gradient rule");
        double[][] corr = {{1, 0, 0, 0}, {0, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}};
        Propagation same = Propagation.propagate("gev_pdf", 1, inputs, corr, null);
        check(Math.abs(same.stdDev() - r.stdDev()) <= 1e-12 * r.stdDev(), "identity correlation");
        double[][] full = {{1, 0.5, 0, 0}, {0.5, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}};
        Propagation corr2 = Propagation.propagate("gev_pdf", 1, inputs, full, null);
        check(corr2.stdDev() != r.stdDev(), "correlation changes std_dev");
        try {
            Propagation.propagate("gev_pdf", 1, inputs, new double[][] {{1}}, null);
            throw new AssertionError("accepted a bad matrix");
        } catch (IllegalArgumentException expected) {
            check(expected.getMessage().contains("square"), "message");
        }
    }

    private static void warnings() {
        List<String> seen = new ArrayList<>();
        Handler handler = new Handler() {
            @Override public void publish(LogRecord record) {
                if (record.getLevel() == Level.WARNING) seen.add(record.getMessage());
            }
            @Override public void flush() {}
            @Override public void close() {}
        };
        Logger logger = Logger.getLogger("com.ricemath.extreme");
        logger.addHandler(handler);
        try {
            Propagation r = Propagation.of(new double[] {1.0, 0.5}, new int[] {1 + 256 * 3}, new double[] {0, 0, 0, 0},
                    4, new String[] {"x", "loc", "scale", "shape"});
            check(r.warnings().size() == 1, "one warning");
            check(r.warnings().get(0).kind().equals("near_limit") && r.warnings().get(0).input() == 2
                    && "scale".equals(r.warnings().get(0).inputName()), "warning names the input");
            check(r.toString().contains("near_limit") && r.toString().contains("scale"), "toString shows the warning");
            check(seen.size() == 1 && seen.get(0).contains("near_limit"), "logged once at WARNING");
            r.toString();
            r.warnings();
            check(seen.size() == 1, "reading does not log again");
        } finally {
            logger.removeHandler(handler);
        }
    }

    private static void availability() {
        Propagation r = Propagation.of(new double[] {1.0, 0.5, Double.NaN, Double.NaN}, new int[] {0, 2 + 256},
                new double[] {1, 2, 3, 4}, 2, null);
        check(!r.isAvailable() && r.isAvailable(0) && !r.isAvailable(1), "availability");
        check(r.value(0) == 1.0 && r.stdDev(0) == 0.5 && r.gradient(0, 1) == 2.0, "available output readable");
        try {
            r.value(1);
            throw new AssertionError("read an unavailable output");
        } catch (ExtremeException error) {
            check(error.kind() == ExtremeException.Kind.NO_VALUE, "kind");
            check(error.detail().reason().contains("unavailable"), "reason");
        }
    }

    /** Runs the checks.
     * @param args unused
     */
    public static void main(String[] args) {
        long start = System.nanoTime();
        constructors();
        invalidStdDev();
        bridge();
        warnings();
        availability();
        check(System.nanoTime() - start < 60_000_000_000L, "under one minute");
        System.out.println("MeasuredTest ok");
    }
}
