package com.ricemath.extreme;

/** The complete example on the Java user page. */
public final class Example {
    private Example() {}

    /** Run the example.
     * @param args unused
     */
    public static void main(String[] args) {
        double level = Extreme.gevReturnLevel(100.0, 10.0, 2.0, 0.1);
        System.out.printf(java.util.Locale.ROOT, "return level: %.6f%n", level);
        System.out.printf(java.util.Locale.ROOT, "exceedance probability: %.6f%n",
                Extreme.gevSf(level, 10.0, 2.0, 0.1));
    }
}
