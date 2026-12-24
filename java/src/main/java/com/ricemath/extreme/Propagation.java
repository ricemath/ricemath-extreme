package com.ricemath.extreme;

import java.lang.System.Logger;
import java.util.ArrayList;
import java.util.List;

/** The result of a propagation call: values, standard deviations, gradients and warnings. */
public final class Propagation {
    private static final Logger LOG = System.getLogger("com.ricemath.extreme");

    /** A note of a result.
     * @param kind "near_limit" or "unavailable"
     * @param output zero-based output position
     * @param input zero-based input position, or -1 when no input is named
     * @param inputName name of the input, or null
     */
    public record Warning(String kind, int output, int input, String inputName) {
        @Override public String toString() {
            return kind + (inputName != null ? " (input " + inputName + ")" : input >= 0 ? " (input " + input + ")" : "")
                    + " on output " + output;
        }
    }

    private final double[] fields;
    private final boolean[] available;
    private final double[] gradients;
    private final int inputs;
    private final List<Warning> warnings;

    private Propagation(double[] fields, boolean[] available, double[] gradients, int inputs, List<Warning> warnings) {
        this.fields = fields;
        this.available = available;
        this.gradients = gradients;
        this.inputs = inputs;
        this.warnings = List.copyOf(warnings);
    }

    /** Builds a result from the raw C output and logs each near_limit warning once at WARNING.
     * @param fields value and standard deviation of each output
     * @param notes the C note of each output
     * @param gradients row-major gradients, outputs times inputs
     * @param inputs the input count
     * @param names input names, or null
     * @return the result
     */
    static Propagation of(double[] fields, int[] notes, double[] gradients, int inputs, String[] names) {
        List<Warning> list = new ArrayList<>();
        boolean[] ok = new boolean[notes.length];
        for (int i = 0; i < notes.length; i++) {
            int kind = notes[i] & 255;
            int input = (notes[i] >>> 8) - 1;
            ok[i] = kind != 2;
            if (kind == 1 || kind == 2) {
                String name = names != null && input >= 0 && input < names.length ? names[input] : null;
                list.add(new Warning(kind == 1 ? "near_limit" : "unavailable", i, input, name));
            }
        }
        Propagation result = new Propagation(fields, ok, gradients, inputs, list);
        for (Warning w : list) {
            if (w.kind().equals("near_limit")) LOG.log(Logger.Level.WARNING, "ricemath extreme: " + w);
        }
        return result;
    }

    /** Calls the C _propagate entry point of a function.
     * @param function C function name without prefix and suffix, for example gev_pdf
     * @param outputs number of outputs of the function
     * @param inputs the measured inputs, in plain argument order
     * @param correlation row-major correlation matrix of the inputs, or null for independent inputs
     * @param names input names for warnings, or null
     * @return the result
     */
    public static Propagation propagate(String function, int outputs, Measured[] inputs, double[][] correlation,
                                        String[] names) {
        int n = inputs.length;
        double[] v = new double[n];
        double[] s = new double[n];
        for (int i = 0; i < n; i++) {
            v[i] = inputs[i].value();
            s[i] = inputs[i].stdDev();
        }
        return propagate(function, outputs, v, s, correlation, names);
    }

    /** Calls the C _propagate entry point of a function with arrays.
     * @param function C function name without prefix and suffix, for example gev_pdf
     * @param outputs number of outputs of the function
     * @param v input values, in plain argument order
     * @param s input standard deviations, in the same order
     * @param correlation square correlation matrix of the inputs, or null for independent inputs
     * @param names input names for warnings, or null
     * @return the result
     */
    public static Propagation propagate(String function, int outputs, double[] v, double[] s, double[][] correlation,
                                        String[] names) {
        int n = v.length;
        if (s.length != n) throw new IllegalArgumentException("values and stdDevs must have the same length");
        if (names != null && names.length != n) throw new IllegalArgumentException("expected " + names.length + " inputs");
        double[] c = null;
        if (correlation != null) {
            c = new double[n * n];
            if (correlation.length != n) throw new IllegalArgumentException("correlation must be square");
            for (int i = 0; i < n; i++) {
                if (correlation[i].length != n) throw new IllegalArgumentException("correlation must be square");
                System.arraycopy(correlation[i], 0, c, i * n, n);
            }
        }
        Object[] raw = Native.propagate(function, outputs, v, s, c);
        return of((double[]) raw[0], (int[]) raw[1], (double[]) raw[2], n, names);
    }

    /** Returns the number of outputs.
     * @return output count
     */
    public int outputs() { return available.length; }

    /** Tells whether every output is available.
     * @return true when no output is unavailable
     */
    public boolean isAvailable() {
        for (boolean b : available) if (!b) return false;
        return true;
    }

    /** Tells whether an output is available.
     * @param output zero-based output position
     * @return true when the output has a value
     */
    public boolean isAvailable(int output) { return available[output]; }

    private void need(int output) {
        if (!available[output]) {
            throw new ExtremeException(new ExtremeException.Detail(ExtremeException.Kind.NO_VALUE.ordinal(),
                    0, 0, 0, 0, 0.0, 0.0, "out", "output " + output + " is unavailable"));
        }
    }

    /** Returns the value of an output.
     * @param output zero-based output position
     * @return value
     * @throws ExtremeException when the output is unavailable
     */
    public double value(int output) { need(output); return fields[2 * output]; }

    /** Returns the standard deviation of an output.
     * @param output zero-based output position
     * @return standard deviation
     * @throws ExtremeException when the output is unavailable
     */
    public double stdDev(int output) { need(output); return fields[2 * output + 1]; }

    /** Returns the value of the first output.
     * @return value
     */
    public double value() { return value(0); }

    /** Returns the standard deviation of the first output.
     * @return standard deviation
     */
    public double stdDev() { return stdDev(0); }

    /** Returns a partial derivative.
     * @param output zero-based output position
     * @param input zero-based input position
     * @return the derivative of the output by the input
     * @throws ExtremeException when the output is unavailable
     */
    public double gradient(int output, int input) { need(output); return gradients[output * inputs + input]; }

    /** Returns the warnings of the result.
     * @return an immutable list
     */
    public List<Warning> warnings() { return warnings; }

    @Override public String toString() {
        StringBuilder b = new StringBuilder("Propagation[");
        for (int i = 0; i < available.length; i++) {
            if (i > 0) b.append(", ");
            b.append(available[i] ? fields[2 * i] + " ± " + fields[2 * i + 1] : "unavailable");
        }
        b.append(']');
        for (Warning w : warnings) b.append(" warning: ").append(w);
        return b.toString();
    }
}
